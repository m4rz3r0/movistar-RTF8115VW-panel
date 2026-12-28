//! Modelo del router en la interfaz: el que el panel ha leído de él
//! (`ModelName` de `cbGetSummary`), no uno fijo.
//!
//! El servidor lo pone en `<html data-modelo>` y en el contexto; al
//! hidratar, el navegador lo lee de `<html data-modelo>`: los dos pintan lo
//! mismo. Mientras no se haya leído ninguno (panel sin router), no hay
//! modelo y la marca es genérica.

use crate::t;
use leptos::prelude::*;

/// Modelo del router de la página (`None`: aún no se conoce).
#[derive(Clone)]
struct ModeloContexto(Option<String>);

/// Lo que se admite como nombre de modelo: letras, cifras, `-`, `_`, `.` y
/// espacios, hasta 32 caracteres. Lo da el router: otra cosa no se enseña.
#[cfg(any(feature = "ssr", feature = "hydrate", test))]
fn admitido(m: &str) -> bool {
    !m.is_empty()
        && m.len() <= 32
        && m.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ' '))
}

/// Pone `modelo` en el contexto de la aplicación.
pub fn provide_modelo(modelo: Option<String>) {
    provide_context(ModeloContexto(modelo));
}

/// Modelo con el que arranca la aplicación: el que el panel ha leído del
/// router, en el servidor; el de `<html data-modelo>` (que puso el
/// servidor) al hidratar.
pub fn modelo_inicial() -> Option<String> {
    if let Some(ModeloContexto(m)) = use_context() {
        return m;
    }
    #[cfg(feature = "ssr")]
    if let Some(s) = use_context::<crate::state::AppState>() {
        return s.catalogo.modelo_leido().filter(|m| admitido(m));
    }
    #[cfg(feature = "hydrate")]
    if let Some(m) = document()
        .document_element()
        .and_then(|e| e.get_attribute("data-modelo"))
        .filter(|m| admitido(m))
    {
        return Some(m);
    }
    None
}

/// Modelo del router de la página, si se conoce.
pub fn use_modelo() -> Option<String> {
    use_context::<ModeloContexto>().and_then(|c| c.0)
}

/// Nombre de la marca: el modelo del router o, sin él, «Router».
pub fn marca() -> String {
    use_modelo().unwrap_or_else(|| t!("comun-marca-router"))
}

#[cfg(test)]
mod tests {
    use super::admitido;

    #[test]
    fn solo_nombres_de_modelo() {
        assert!(admitido("RTF8115VW") && admitido("RTF8316VW") && admitido("HGU-2 v1.0"));
        assert!(!admitido("") && !admitido("<b>x</b>") && !admitido(&"a".repeat(33)));
    }
}
