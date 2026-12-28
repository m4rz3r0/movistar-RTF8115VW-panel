//! Panel web del router Askey RTF8115VW: Leptos (SSR + hidratación) sobre Axum.
//!
//! Con la feature `ssr` se compila el servidor; con `hydrate`, la parte que se
//! ejecuta en el navegador (WASM).

// Los tipos de vista anidados de los gráficos (`ui/charts/franja.rs`) superan
// la profundidad de consultas por defecto (128) al compilar la hidratación en
// release; sin esto `cargo leptos build --release` no compila.
#![recursion_limit = "256"]

pub mod ajustes_router;
pub mod app;
pub mod auth;
pub mod contrasena_forma;
pub mod contrasena_router;
pub mod copia_router;
pub mod dispositivos;
pub mod instalar;
pub mod panel_ajustes;
pub mod registro_router;
pub mod tema;
pub mod ui;
pub mod validacion_real;
pub mod vista;

#[cfg(feature = "ssr")]
pub mod changes;
#[cfg(feature = "ssr")]
pub mod cli;
#[cfg(feature = "ssr")]
pub mod config;
#[cfg(feature = "ssr")]
pub mod crypto;
#[cfg(feature = "ssr")]
pub mod db;
#[cfg(feature = "ssr")]
pub mod estaticos;
#[cfg(feature = "ssr")]
pub mod fotos;
#[cfg(feature = "ssr")]
pub mod instancia;
#[cfg(feature = "ssr")]
pub mod lecturas;
#[cfg(feature = "ssr")]
pub mod poller;
#[cfg(feature = "ssr")]
pub mod redes;
#[cfg(feature = "ssr")]
pub mod salud;
#[cfg(feature = "ssr")]
pub mod security;
#[cfg(feature = "ssr")]
pub mod series;
#[cfg(feature = "ssr")]
pub mod servidor;
#[cfg(feature = "ssr")]
pub mod state;

#[cfg(feature = "ssr")]
pub use server::build_router;

#[cfg(feature = "ssr")]
mod server {
    use crate::{
        app::{App, shell},
        auth, security,
        state::AppState,
    };
    use axum::{
        Json, Router,
        extract::{ConnectInfo, Request, State},
        http::StatusCode,
        middleware,
        response::Response,
        routing::get,
    };
    use leptos::prelude::provide_context;
    use leptos_axum::{AxumRouteListing, LeptosRoutes, generate_route_list};
    use serde_json::{Value, json};
    use std::{net::SocketAddr, sync::OnceLock};

    /// Rutas de la aplicación, generadas una sola vez por proceso. Leptos las
    /// saca renderizando `App` con la carga de recursos suspendida mediante un
    /// indicador global: si se generasen con el panel ya sirviendo (otro
    /// `build_router` en el mismo proceso, como en las pruebas), un recurso
    /// que empezase a cargar en ese momento esperaría para siempre y su
    /// página no terminaría. Todo render va después de construir algún
    /// router, así que tras la primera vez el indicador ya no se toca.
    fn rutas() -> Vec<AxumRouteListing> {
        static RUTAS: OnceLock<Vec<AxumRouteListing>> = OnceLock::new();
        RUTAS.get_or_init(|| generate_route_list(App)).clone()
    }

    /// Construye el router Axum completo: rutas Leptos (páginas con sesión
    /// obligatoria salvo `/login`; server functions en `/api/*`, que la
    /// comprueban ellas mismas), `/health`, ficheros estáticos (con su caché
    /// del navegador: [`crate::estaticos`]), freno de CSRF en `/api/*` y
    /// cabeceras de seguridad en todas las respuestas.
    pub fn build_router(state: AppState) -> Router {
        let routes = rutas();
        Router::new()
            .leptos_routes(&state, routes, {
                let options = state.leptos.clone();
                move || shell(options.clone())
            })
            .route("/measure", get(medir))
            // Solo afecta a las rutas ya registradas (las de Leptos): `/health`
            // y los ficheros estáticos quedan públicos.
            .route_layer(middleware::from_fn_with_state(
                state.clone(),
                auth::require_page_session,
            ))
            .route("/health", get(salud))
            // El mismo, con el nombre que conocen todas las versiones: es el
            // que pide quien las instala (deploy/linux), que así puede
            // comprobar también la vuelta a una anterior.
            .route("/salud", get(salud))
            .merge(crate::estaticos::rutas(&state.leptos))
            .fallback(no_encontrada)
            .layer(middleware::from_fn(direcciones_de_antes))
            .layer(middleware::from_fn_with_state(
                state.clone(),
                security::csrf,
            ))
            .layer(middleware::from_fn(crate::estaticos::cabeceras))
            .layer(security::layer())
            .with_state(state)
    }

    /// La página «no existe», con su 404.
    async fn no_encontrada(State(state): State<AppState>, req: Request) -> Response {
        let options = state.leptos.clone();
        let mut resp = leptos_axum::render_app_async_with_context(
            move || provide_context(state.clone()),
            move || shell(options.clone()),
        )(req)
        .await;
        // Si la página ya puso otro (una redirección), se respeta.
        if resp.status() == StatusCode::OK {
            *resp.status_mut() = StatusCode::NOT_FOUND;
        }
        resp
    }

    /// `/measure?n=…`: `n` octetos que no se comprimen, para que el navegador
    /// mida su conexión con la casa («¿Va lento?»). Con sesión.
    async fn medir(
        axum::extract::RawQuery(q): axum::extract::RawQuery,
    ) -> axum::response::Response {
        use axum::{body::Bytes, http::header, response::IntoResponse};
        const TOPE: usize = 4_000_000;
        static RUIDO: OnceLock<Bytes> = OnceLock::new();
        let n = q
            .as_deref()
            .and_then(|q| q.strip_prefix("n="))
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(1)
            .min(TOPE);
        let ruido = RUIDO.get_or_init(|| {
            let mut x = 0x9E37_79B9_7F4A_7C15_u64;
            let mut v = Vec::with_capacity(TOPE);
            while v.len() < TOPE {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                v.extend_from_slice(&x.to_le_bytes());
            }
            v.into()
        });
        let cabeceras = [
            (header::CONTENT_TYPE, "application/octet-stream"),
            (header::CACHE_CONTROL, "no-store"),
        ];
        (cabeceras, ruido.slice(..n)).into_response()
    }

    /// Las direcciones de las páginas de antes (en castellano: `/ajustes/…`,
    /// `/historial`…) llevan a las nuevas con un 308, con su consulta: los
    /// marcadores siguen valiendo ([`crate::ui::rutas::ruta_nueva`]).
    async fn direcciones_de_antes(req: Request, next: middleware::Next) -> Response {
        use axum::http::{HeaderValue, Method, header};
        use axum::response::IntoResponse;
        if matches!(*req.method(), Method::GET | Method::HEAD)
            && let Some(nueva) = crate::ui::rutas::ruta_nueva(req.uri().path())
        {
            let destino = match req.uri().query() {
                Some(q) => format!("{nueva}?{q}"),
                None => nueva,
            };
            if let Ok(v) = HeaderValue::from_str(&destino) {
                return (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, v)]).into_response();
            }
        }
        next.run(req).await
    }

    /// Comprobación de vida para quien instala las versiones (sin login). No
    /// consulta al router (una petición propia competiría con la sesión del panel):
    /// `router` dice cómo acabó la última comunicación real con él
    /// ([`crate::salud::router_en_salud`]). `ok` es siempre `true`: el panel funciona.
    /// La versión, para saber cuál ha arrancado, solo se la dice al propio equipo
    /// ([`crate::salud::es_del_equipo`]).
    async fn salud(State(state): State<AppState>, req: Request) -> Json<Value> {
        let router = crate::salud::router_en_salud(&state.hgu);
        let mut dice = json!({"ok": true, "router": router});
        let de = req.extensions().get::<ConnectInfo<SocketAddr>>();
        if de.is_some_and(|de| {
            crate::salud::es_del_equipo(de.ip(), req.headers(), state.cfg.listen.ip())
        }) {
            dice["version"] = env!("CARGO_PKG_VERSION").into();
        }
        Json(dice)
    }
}

/// Punto de entrada del WASM: hidrata el HTML que generó el servidor.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(app::App);
    // Marca de «raíz hidratada»: quita el aviso de que falta JavaScript
    // (`.aviso-sin-hidratar`).
    if let Some(body) = leptos::prelude::document().body() {
        let _ = body.set_attribute("data-hidratado", "");
    }
}
