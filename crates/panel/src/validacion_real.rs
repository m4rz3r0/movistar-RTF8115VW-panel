//! Interruptores de las funciones que dependían de una prueba en el router
//! real.
//!
//! Con una función desactivada ([`Desactivadas::motivo`] da `Some(clave)`),
//! la interfaz no la ofrece (solo enseña el valor y una nota con el
//! motivo) y el servidor responde 409 sin escribir: lo comprueban la
//! tarjeta y, para todo lo que entra por el gestor (Biblioteca o petición
//! fabricada), `planificar_especial`. El deshacer y la reversión de lo ya
//! hecho siguen funcionando.
//!
//! Estado de la 1.0, tras la validación en el router real
//! ([`en_la_version`]):
//!
//! - `SinPing` («No responder al ping desde internet»): desactivada. Con
//!   la regla puesta, el router sigue respondiendo al ping desde internet:
//!   otra regla del cortafuegos del operador lo permite.
//!
//! Es aparte de la lista blanca de escrituras del catálogo
//! (`comprobada` en `funciones.toml`): `scbidirectionalflt.cmd` está
//! comprobada (la regla se pone y se quita), pero «sin ping» no sirve en
//! este router.
//!
//! Lo que vale en un proceso lo decide su gestor de cambios
//! (`ChangeManager::desactivadas`): los valores de la versión, salvo en las
//! pruebas contra router-sim, que lo habilitan todo para recorrer sus
//! caminos felices (`Config::habilitar_todo`, `RP_E2E_HABILITAR_TODO=1`, el
//! mismo interruptor que da por comprobado el catálogo y que solo atiende
//! un binario de depuración). La interfaz no los calcula: los recibe del
//! servidor con la página ([`Desactivadas`] en cada elemento).

use serde::{Deserialize, Serialize};

/// Clave del motivo de un 409 al pedir una escritura que no está
/// comprobada en el router real (`comprobada` en el catálogo).
pub const SIN_COMPROBAR: &str = "funcion-sin-comprobar";

/// Clave del motivo de un campo que la web del modelo del router no manda
/// (`en = { MODELO = false }` en el catálogo): se ve, pero no se cambia.
pub const NO_LO_GUARDA: &str = "campo-no-lo-guarda-este-router";

/// Funciones que dependían de la validación en el router real.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Funcion3 {
    /// «No responder al ping desde internet».
    SinPing,
}

impl Funcion3 {
    pub const TODAS: [Funcion3; 1] = [Funcion3::SinPing];
}

/// Clave del motivo por el que `f` está desactivada en esta versión, o
/// `None` si está habilitada (ver el módulo). Es lo que vale en producción;
/// el servidor y la interfaz no la consultan directamente, sino a través
/// del gestor ([`Desactivadas`]).
pub const fn en_la_version(f: Funcion3) -> Option<&'static str> {
    match f {
        Funcion3::SinPing => Some(motivo(f)),
    }
}

/// Clave del motivo de cada función, para cuando está desactivada.
pub const fn motivo(f: Funcion3) -> &'static str {
    match f {
        Funcion3::SinPing => "funcion-no-disponible-sin-ping",
    }
}

/// Qué funciones pendientes de validar tiene desactivadas un proceso del
/// panel. Lo calcula el servidor y viaja a la interfaz; sin él
/// (`Default`), las de la versión.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Desactivadas {
    sin_ping: bool,
}

impl Desactivadas {
    /// Las desactivadas según `desactivada`.
    pub fn segun(desactivada: impl Fn(Funcion3) -> bool) -> Desactivadas {
        Desactivadas {
            sin_ping: desactivada(Funcion3::SinPing),
        }
    }

    /// Las de esta versión ([`en_la_version`]).
    pub fn de_la_version() -> Desactivadas {
        Desactivadas::segun(|f| en_la_version(f).is_some())
    }

    /// Ninguna: todas habilitadas.
    pub fn ninguna() -> Desactivadas {
        Desactivadas::segun(|_| false)
    }

    /// Clave del motivo por el que `f` está desactivada, o `None` si está
    /// habilitada.
    pub fn motivo(self, f: Funcion3) -> Option<&'static str> {
        let desactivada = match f {
            Funcion3::SinPing => self.sin_ping,
        };
        desactivada.then(|| motivo(f))
    }
}

impl Default for Desactivadas {
    fn default() -> Self {
        Desactivadas::de_la_version()
    }
}

/// El router es de un modelo en el que el panel aún escribe menos que en el
/// de partida: solo lo comprobado en él (`comprobada_en` del catálogo). Lo
/// demás se ve y no se cambia; la interfaz lo dice una vez, con esto.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeloParcial {
    /// `ModelName` del router.
    pub modelo: String,
    /// Escrituras y acciones comprobadas en él.
    pub comprobadas: u32,
    /// Las comprobadas en el modelo de partida.
    pub total: u32,
}

/// [`ModeloParcial`] del router de ahora, o `None` si el panel escribe en
/// él todo lo comprobado en el de partida (es ese modelo, o las pruebas
/// contra router-sim lo habilitan todo).
#[cfg(feature = "ssr")]
pub fn modelo_parcial(c: &catalogo::Catalogo) -> Option<ModeloParcial> {
    let cuenta = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let total = cuenta(c.comprobadas().count());
    let comprobadas = cuenta(
        c.todas()
            .iter()
            .filter(|f| f.comprobada() && c.escribible(f))
            .count(),
    );
    (comprobadas < total).then(|| ModeloParcial {
        modelo: c.modelo(),
        comprobadas,
        total,
    })
}

/// ¿Se escribe `a`? No si alguno de sus campos lo escribe una función sin
/// comprobar en el router real (el servidor les pone [`SIN_COMPROBAR`]): en
/// una lista, la plantilla de una fila nueva, que usa la misma función que
/// edita y borra las filas.
pub fn escribible(a: &crate::ajustes_router::AjusteVista) -> bool {
    !a.campos
        .iter()
        .any(|c| c.solo_lectura.as_deref() == Some(SIN_COMPROBAR))
}

/// Las desactivadas del servidor de `state`: las de su gestor de cambios
/// o, sin él, las de la versión.
#[cfg(feature = "ssr")]
pub(crate) fn del_servidor(state: &crate::state::AppState) -> Desactivadas {
    state
        .cambios()
        .map_or_else(Desactivadas::de_la_version, |g| g.desactivadas())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Las claves de los motivos existen en los dos idiomas.
    #[test]
    fn motivos_con_texto() {
        for f in Funcion3::TODAS {
            for idioma in i18n::Idioma::TODOS {
                assert!(i18n::existe(idioma, motivo(f)), "{f:?} {idioma:?}");
            }
        }
    }

    /// Los valores de la 1.0, tras la validación en el router real: «sin
    /// ping», desactivada con su motivo.
    #[test]
    fn valores_de_la_1_0() {
        assert_eq!(
            en_la_version(Funcion3::SinPing),
            Some("funcion-no-disponible-sin-ping")
        );
        let d = Desactivadas::default();
        for f in Funcion3::TODAS {
            assert_eq!(d.motivo(f), en_la_version(f), "{f:?}");
        }
    }

    /// `ninguna` las habilita todas; `segun` desactiva solo lo pedido.
    #[test]
    fn ninguna_y_segun() {
        for f in Funcion3::TODAS {
            assert_eq!(Desactivadas::ninguna().motivo(f), None);
            let solo = Desactivadas::segun(|g| g == f);
            for g in Funcion3::TODAS {
                assert_eq!(solo.motivo(g), (g == f).then(|| motivo(g)), "{f:?} {g:?}");
            }
        }
    }
}
