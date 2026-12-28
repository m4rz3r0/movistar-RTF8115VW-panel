//! Lo esencial de un elemento en una línea: sus primeros valores.

use super::super::campo::{etiqueta, texto_legible};
use crate::ajustes_router::ElementoVista;
use crate::t;
use crate::ui::i18n::traducir;
use ajustes::ValorLegible;

/// Cuántos valores caben en la línea.
const MAX: usize = 2;

/// Lo esencial: en una red wifi, su nombre y cuántos hay; en lo demás, los
/// primeros valores. Un número o una opción no dicen nada sin su nombre; un
/// «no», tampoco.
pub(super) fn linea(e: &ElementoVista) -> String {
    let conectados = e
        .datos
        .iter()
        .find(|d| d.clave == "ajustes-dato-conectados")
        .and_then(|d| match &d.valor {
            ValorLegible::Texto(n) => n.parse::<u32>().ok(),
            _ => None,
        })
        .map(|n| t!("casa-equipos", n = n));
    let campo = |clave: &str| {
        e.ajustes
            .iter()
            .flat_map(|a| a.campos.iter())
            .find(|c| c.clave == clave)
    };
    let valores = e.datos.iter().filter_map(|d| {
        let c = campo(&d.clave);
        let nombre = || c.map_or_else(|| traducir(&d.clave, None), etiqueta);
        match &d.valor {
            ValorLegible::Booleano(si) => si.then(nombre),
            ValorLegible::Opcion(v) => {
                let v = c.map_or_else(|| v.clone(), |c| texto_legible(c, v));
                Some(format!("{}: {}", nombre(), v))
            }
            ValorLegible::Texto(v) if v.is_empty() => None,
            ValorLegible::Texto(v) if v.bytes().all(|b| b.is_ascii_digit()) => {
                Some(format!("{}: {v}", nombre()))
            }
            ValorLegible::Texto(v) => Some(v.clone()),
            ValorLegible::Desconocido(_) | ValorLegible::Secreto => None,
        }
    });
    let l: Vec<String> = match &e.ssid {
        Some(s) => [Some(s.clone()), conectados]
            .into_iter()
            .flatten()
            .collect(),
        None => valores.take(MAX).collect(),
    };
    if l.is_empty() {
        return e
            .ajustes
            .first()
            .map(|a| traducir(&format!("{}-desc", a.clave), None))
            .unwrap_or_default();
    }
    l.join(" · ")
}
