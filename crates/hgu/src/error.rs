//! Errores del cliente del router.
//!
//! Sus textos (`Display`) son para el registro del servidor y están en
//! castellano. Lo que ve el usuario lo traduce el panel a partir de la
//! variante (y del [`Rechazo`]), nunca de este texto.

use thiserror::Error;

/// Por qué el router no dejó iniciar sesión.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rechazo {
    /// No acepta el usuario o la contraseña.
    Credenciales,
    /// `Result` 21 de `cbCheckLogin` (RTF8316VW): bloqueado por demasiados
    /// intentos fallidos, hasta que el router lo levante.
    Bloqueado,
    /// `Result` 22 de `cbCheckLogin` (RTF8316VW): ya hay otra sesión de
    /// administración abierta.
    OtraSesion,
}

impl std::fmt::Display for Rechazo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Rechazo::Credenciales => "el router rechazó usuario o contraseña",
            Rechazo::Bloqueado => {
                "el router tiene bloqueado el inicio de sesión por demasiados intentos \
                 fallidos: hay que esperar a que lo levante"
            }
            Rechazo::OtraSesion => "el router ya tiene abierta otra sesión de administración",
        })
    }
}

/// Errores de `Client`. Nunca contienen la contraseña.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum Error {
    /// Fallo de red o de transporte HTTP.
    #[error("error de red: {0}")]
    Network(String),
    /// El router rechazó las credenciales.
    #[error("autenticación rechazada: {0}")]
    Auth(Rechazo),
    /// La sesión sigue caducada tras volver a iniciar sesión.
    #[error("sesión caducada: {0}")]
    SessionExpired(String),
    /// El router respondió con `Result` distinto de 0.
    #[error("la llamada {name} falló (Result={result}): {error}")]
    CallFailed {
        name: String,
        /// Valor de `Result`.
        result: String,
        /// Texto de `Error`, si lo hay.
        error: String,
    },
    /// Todavía no se han dado la dirección y las credenciales del router.
    #[error("router sin configurar")]
    NoConfigurado,
    #[error("respuesta inesperada: {0}")]
    Unexpected(String),
    /// Ninguna posición de una lista tiene la instancia que se busca por su
    /// id ([`Client::call_por_id`](crate::Client::call_por_id)).
    #[error("instancia no encontrada: {0}")]
    SinInstancia(String),
}
