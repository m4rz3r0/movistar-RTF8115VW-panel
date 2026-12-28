//! Derivados de Sistema: la hora, la copia del tráfico y la franja de resumen.

use super::*;

/// `derivado:estado_hora`: el router se pone en hora por internet o no.
pub(super) fn estado_hora(ctx: &Contexto) -> (EstadoVisual, String) {
    segun(
        si_no(ctx, "sistema.hora", "activa"),
        (EstadoVisual::Emite, "ajustes-estado-hora-si"),
        (EstadoVisual::Apagada, "ajustes-estado-hora-no"),
    )
}

/// `derivado:estado_diagnostico`: la copia del tráfico encendida enseña
/// todo el tráfico a quien se enchufe a esa toma (en ámbar).
pub(super) fn estado_diagnostico(ctx: &Contexto) -> (EstadoVisual, String) {
    segun(
        si_no(ctx, "sistema.diagnostico", "espejo"),
        (EstadoVisual::Atencion, "ajustes-estado-diagnostico-si"),
        (EstadoVisual::Apagada, "ajustes-estado-diagnostico-no"),
    )
}
