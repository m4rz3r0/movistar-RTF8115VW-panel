//! Derivados de Seguridad: la gestión remota, el cortafuegos y la franja de
//! resumen.

use super::*;

/// La gestión remota: encendida (`Some(true)`), apagada o no se sabe.
fn gestion_remota(ctx: &Contexto) -> Option<bool> {
    match texto(ctx, "seguridad.gestion_remota", "activa")? {
        "encendida" => Some(true),
        "apagada" => Some(false),
        _ => None,
    }
}

/// `derivado:estado_gestion_remota`: encendida es una puerta de entrada
/// desde internet (en ámbar); apagada, en gris.
pub(super) fn estado_gestion_remota(ctx: &Contexto) -> (EstadoVisual, String) {
    segun(
        gestion_remota(ctx),
        (EstadoVisual::Atencion, "ajustes-estado-gestion-remota-si"),
        (EstadoVisual::Apagada, "ajustes-estado-gestion-remota-no"),
    )
}

/// `derivado:estado_cortafuegos`: si el router responde al ping desde
/// internet, por versión (en ámbar), si solo está la regla del panel (de
/// IPv4, sin afirmar su efecto) o si nada lo abre.
pub(super) fn estado_cortafuegos(ctx: &Contexto) -> (EstadoVisual, String) {
    use super::super::cortafuegos as cf;
    match cf::filtros(ctx) {
        Some(f) => {
            let (estado, clave) = cf::estado(cf::ping(&f));
            (estado, clave.to_owned())
        }
        None => (
            EstadoVisual::Atencion,
            "ajustes-estado-desconocido".to_owned(),
        ),
    }
}
