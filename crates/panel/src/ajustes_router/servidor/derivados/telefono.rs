//! Derivados de Teléfono: la línea, el teléfono por internet, el paso
//! directo y la franja de resumen.

use super::*;

/// `derivado:estado_linea`: la línea, activa o apagada.
pub(super) fn estado_linea(ctx: &Contexto) -> (EstadoVisual, String) {
    segun(
        si_no(ctx, "telefono.linea", "activa"),
        (EstadoVisual::Emite, "ajustes-estado-linea-si"),
        (EstadoVisual::Apagada, "ajustes-estado-linea-no"),
    )
}

/// `derivado:estado_voz`: el teléfono por internet apagado o, encendido,
/// si el router está registrado en el operador. Encendido y con un registro
/// que no se reconoce, solo «Encendido».
pub(super) fn estado_voz(ctx: &Contexto) -> (EstadoVisual, String) {
    let encendido = si_no(ctx, "telefono.sip_oculto", "activo");
    let si = match texto(ctx, "telefono.sip_oculto", "estado_registro") {
        Some("registrada") => (EstadoVisual::Emite, "ajustes-estado-voz-registrada"),
        Some("sin_registrar") => (EstadoVisual::Atencion, "ajustes-estado-voz-sin-registrar"),
        _ => (EstadoVisual::Emite, "ajustes-estado-voz-si"),
    };
    segun(
        encendido,
        si,
        (EstadoVisual::Apagada, "ajustes-estado-voz-no"),
    )
}

/// ¿Paso directo del fax? Es un desplegable (desactivado, automático,
/// siempre): solo «desactivado» es que no.
fn fax(ctx: &Contexto) -> Option<bool> {
    texto(ctx, "telefono.fisico", "fax").map(|o| o != "no")
}

/// `derivado:estado_paso_directo`: el del fax (el de los módems va en sus
/// datos).
pub(super) fn estado_paso_directo(ctx: &Contexto) -> (EstadoVisual, String) {
    segun(
        fax(ctx),
        (EstadoVisual::Emite, "ajustes-estado-paso-directo-si"),
        (EstadoVisual::Apagada, "ajustes-estado-paso-directo-no"),
    )
}
