//! Lo común de las server functions: el estado del panel y los errores
//! con su código HTTP.

use crate::state::AppState;
use axum::http::StatusCode;
use leptos::prelude::*;
use leptos_axum::ResponseOptions;

/// El estado del panel de la petición.
pub fn app_state() -> Result<AppState, ServerFnError> {
    use_context::<AppState>().ok_or_else(|| ServerFnError::new(crate::t!("comun-error-interno")))
}

/// Un error con el código HTTP `status` y el texto `msg` (ya traducido).
pub fn fallo(status: StatusCode, msg: impl Into<String>) -> ServerFnError {
    if let Some(resp) = use_context::<ResponseOptions>() {
        resp.set_status(status);
    }
    ServerFnError::new(msg.into())
}

/// Un error del propio panel: el detalle va al registro con un id corto, y
/// a quien lo pidió, un 500 con ese id para buscarlo.
pub fn interno(e: impl std::fmt::Display) -> ServerFnError {
    let mut id = [0u8; 4];
    // Sin generador aleatorio, los milisegundos: el id solo sirve para
    // encontrar la línea del registro.
    if getrandom::fill(&mut id).is_err() {
        id = (crate::series::now_ms() as u32).to_be_bytes();
    }
    let id: String = id.iter().map(|b| format!("{b:02x}")).collect();
    tracing::error!(id, "error interno: {e}");
    fallo(
        StatusCode::INTERNAL_SERVER_ERROR,
        crate::t!("comun-error-interno-id", id = id),
    )
}
