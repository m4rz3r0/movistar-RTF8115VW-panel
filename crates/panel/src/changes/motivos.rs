//! Motivos del gestor con texto propio: la regla «sin ping» ya puesta y las
//! funciones desactivadas en este router.

use super::CambioError;

/// Código HTTP y clave i18n de los motivos del gestor que las pantallas
/// enseñan con su propio texto: la regla «sin ping» ya puesta, las escrituras sin comprobar en el router real y
/// las funciones desactivadas en este router ([`crate::validacion_real`]).
/// `None`: cada pantalla da su texto genérico.
pub fn motivo_con_texto(e: &CambioError) -> Option<(u16, &'static str)> {
    use crate::validacion_real::{Funcion3, motivo};
    let mut desactivadas = vec![crate::validacion_real::SIN_COMPROBAR];
    desactivadas.extend(Funcion3::TODAS.map(motivo));
    let entre = |m: &super::Motivo, claves: &[&'static str]| {
        claves.iter().copied().find(|c| m.tiene_clave(c))
    };
    match e {
        CambioError::Bloqueada(m) => entre(m, &desactivadas).map(|c| (409, c)),
        CambioError::InstanciaCambiada(m) => {
            entre(m, &[super::SIN_PING_YA_PUESTA]).map(|c| (409, c))
        }
        _ => None,
    }
}
