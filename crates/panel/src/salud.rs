//! El campo `router` de `/health`: cómo acabó la última comunicación real del
//! panel con el router ([`hgu::Client::contacto`]), sin hacer ninguna
//! petición propia.

use axum::http::HeaderMap;
use hgu::client::{Contacto, EstadoContacto};
use std::{net::IpAddr, time::Duration};

/// Sin ninguna comunicación en este plazo, no se sabe si el router responde
/// (el sondeo le pregunta cada 10 s; tras errores, como mucho cada 60 s).
pub const RECIENTE: Duration = Duration::from_secs(120);

/// `sin_configurar` sin router configurado; `pendiente` si aún no ha habido
/// ninguna comunicación (justo al arrancar); `ok` si la última respondió y
/// hace menos de [`RECIENTE`]; `error` si no respondió, si rechazó las
/// credenciales o si hace demasiado de la última.
pub fn router_en_salud(hgu: &hgu::Client) -> &'static str {
    if !hgu.configurado() {
        return "sin_configurar";
    }
    estado(hgu.contacto())
}

/// ¿Pregunta alguien desde el propio equipo (o la propia jail, donde lo local
/// lleva la dirección en la que se escucha)? Lo que trae un proxy es de otro,
/// aunque el proxy esté en el mismo equipo.
pub fn es_del_equipo(de: IpAddr, cabeceras: &HeaderMap, escucha: IpAddr) -> bool {
    let de = de.to_canonical();
    (de.is_loopback() || de == escucha.to_canonical()) && !cabeceras.contains_key("x-forwarded-for")
}

fn estado(c: Option<Contacto>) -> &'static str {
    match c {
        None => "pendiente",
        Some(Contacto {
            cuando,
            estado: EstadoContacto::Responde,
        }) if cuando.elapsed() < RECIENTE => "ok",
        Some(_) => "error",
    }
}
