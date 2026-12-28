//! Ficheros de la web (`/pkg/*`, `/fonts/*` y el icono) y caché del navegador.
//!
//! cargo-leptos compila el wasm, el JS y el CSS con un hash de su contenido
//! en el nombre (`hash-files` en `Cargo.toml`) y deja los hashes en
//! `<site>/hash.txt`, dentro de la web que copia el despliegue. Con
//! `--precompress` (la compilación de las releases)
//! deja además las versiones `.br` y `.gz`, que se sirven según
//! `Accept-Encoding`, sin gastar CPU por petición.
//!
//! No los sirve el manejador de Leptos (`file_and_error_handler`): ese busca
//! las cabeceras que tenga que poner en el dueño reactivo que quede en su
//! hilo, que puede ser el de una página a medio hacer, y se las quita. La
//! página sale entonces sin el nonce de su CSP y el navegador no ejecuta nada.
//!
//! - Un fichero de `/pkg` con hash en el nombre no cambia nunca: caché de un
//!   año, `immutable`.
//! - Uno sin hash (una compilación sin `hash.txt`), `no-cache`: se revalida.
//! - Las fuentes, como lo que lleva hash; el icono, un día.
//! - Las páginas HTML, `no-store`: llevan datos del router y de la sesión.

use axum::{
    Router,
    extract::Request,
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::Response,
};
use leptos::prelude::LeptosOptions;
use std::path::Path;
use tower_http::services::ServeDir;

/// Nombre del fichero de hashes dentro de la web (ver `hash-file-name` en
/// `Cargo.toml`, relativo a `target/<perfil>`).
const FICHERO_HASH: &str = "hash.txt";

/// El icono de la pestaña.
const ICONO: &str = "/icono.svg";

/// Lo que lee el móvil al añadir el panel a la pantalla de inicio.
const MANIFIESTO: &str = "/manifest.webmanifest";

const INMUTABLE: &str = "public, max-age=31536000, immutable";
const UN_DIA: &str = "public, max-age=86400";
const REVALIDAR: &str = "no-cache";
const SIN_GUARDAR: &str = "no-store";

/// Usa los nombres con hash si la web trae `hash.txt` (Leptos lo busca por
/// la ruta absoluta que se fija aquí). Sin él, los nombres sin hash.
pub fn configurar_hash(opciones: &mut LeptosOptions) {
    let ruta = Path::new(opciones.site_root.as_ref()).join(FICHERO_HASH);
    let ruta = std::path::absolute(&ruta).unwrap_or(ruta);
    opciones.hash_files = ruta.is_file();
    opciones.hash_file = ruta.to_string_lossy().as_ref().into();
}

/// Las rutas de los ficheros de la web. Públicas: `/login` los necesita.
pub fn rutas<S: Clone + Send + Sync + 'static>(opciones: &LeptosOptions) -> Router<S> {
    let raiz = Path::new(opciones.site_root.as_ref());
    let carpeta = |nombre| {
        ServeDir::new(raiz.join(nombre))
            .append_index_html_on_directories(false)
            .precompressed_br()
            .precompressed_gzip()
    };
    Router::new()
        .nest_service("/pkg", carpeta("pkg"))
        .nest_service("/fonts", carpeta("fonts"))
        .route(ICONO, axum::routing::get(icono))
        .route(MANIFIESTO, axum::routing::get(manifiesto))
}

/// Dentro del programa y sin fecha: en un paquete todos los ficheros llevan la
/// misma, y el navegador daría por bueno el icono de una versión anterior.
async fn icono() -> impl axum::response::IntoResponse {
    let tipo = (header::CONTENT_TYPE, "image/svg+xml");
    ([tipo], include_str!("../public/icono.svg"))
}

async fn manifiesto() -> impl axum::response::IntoResponse {
    let tipo = (header::CONTENT_TYPE, "application/manifest+json");
    ([tipo], include_str!("manifest.webmanifest"))
}

/// ¿Lleva `nombre` un hash de cargo-leptos (`panel.<hash>.<ext>`, con la
/// extensión de compresión si la hay)?
fn con_hash(nombre: &str) -> bool {
    let nombre = nombre
        .strip_suffix(".br")
        .or_else(|| nombre.strip_suffix(".gz"))
        .unwrap_or(nombre);
    let partes: Vec<&str> = nombre.split('.').collect();
    partes.len() == 3
        && partes[1].len() >= 16
        && partes[1]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Middleware: `Cache-Control` de los ficheros, de las páginas y de las
/// server functions (si la respuesta no trae ya el suyo). Las de
/// `/api/` van con `no-store` aunque su función no lo pida: muchas llevan
/// datos de la red o secretos.
pub async fn cabeceras(req: Request, next: Next) -> Response {
    let api = req.uri().path().starts_with("/api/");
    let pkg = req
        .uri()
        .path()
        .strip_prefix("/pkg/")
        .map(|n| con_hash(n.rsplit('/').next().unwrap_or(n)));
    let otro = match req.uri().path() {
        ICONO | MANIFIESTO => Some(UN_DIA),
        r if r.starts_with("/fonts/") => Some(INMUTABLE),
        _ => None,
    };
    let mut resp = next.run(req).await;
    let html = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.starts_with("text/html"));
    // Un 304 repite las cabeceras de caché del 200 (RFC 9110 §15.4.5).
    let servido = resp.status().is_success() || resp.status() == StatusCode::NOT_MODIFIED;
    let valor = match pkg {
        Some(_) if !servido => None,
        Some(true) => Some(INMUTABLE),
        Some(false) => Some(REVALIDAR),
        None if html || api => Some(SIN_GUARDAR),
        None => otro.filter(|_| servido),
    };
    if let Some(v) = valor {
        resp.headers_mut()
            .entry(header::CACHE_CONTROL)
            .or_insert(HeaderValue::from_static(v));
    }
    // El mismo fichero va comprimido o no según `Accept-Encoding`: que una
    // caché intermedia no sirva una versión a quien no la entiende.
    if pkg.is_some() && servido && !resp.headers().contains_key(header::VARY) {
        resp.headers_mut()
            .insert(header::VARY, HeaderValue::from_static("accept-encoding"));
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_los_nombres_con_hash() {
        assert!(con_hash("panel.Ab3_x-9QwErTyUiOpAsDfG.wasm"));
        assert!(con_hash("panel.Ab3_x-9QwErTyUiOpAsDfG.wasm.br"));
        assert!(con_hash("panel.Ab3_x-9QwErTyUiOpAsDfG.css.gz"));
        assert!(!con_hash("panel.wasm"));
        assert!(!con_hash("panel.wasm.br"));
        assert!(!con_hash("panel_bg.wasm.d.ts"));
    }
}
