//! Usuarios de la web del router simulado: la tabla, su lista y los inicios
//! de sesión.

use crate::estado::FixtureKey;
use crate::xml::leaf;
use hgu::xml::XmlNode;
use std::collections::HashMap;

/// Lectura de la lista de usuarios.
pub(crate) const LISTA: &str = "cbGetUserList";
/// Contraseña de los usuarios de las fixtures que no son el del simulador.
const CONTRASENA_NEUTRA: &str = "clave-de-prueba-1";

/// Un usuario de la web del router.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Usuario {
    pub(crate) nombre: String,
    pub(crate) contrasena: String,
    /// Papel: `system`, `admin` o `user`.
    pub(crate) grupo: String,
}

/// Los usuarios de partida: los papeles de la fixture de la lista, en orden
/// (sin ella, los tres del router real), con nombres neutros en lugar de
/// los tapados (`X-REDACTED-X`): `operador01` el `system`, el del
/// simulador (`user`) el primer `admin` e `invitado1` el primer `user`.
pub(crate) fn de_partida(
    fixtures: &HashMap<FixtureKey, String>,
    user: &str,
    password: &str,
) -> Vec<Usuario> {
    let papeles: Vec<String> = fixtures
        .get(&(LISTA.to_owned(), Vec::new()))
        .and_then(|raw| hgu::xml::parse_response(LISTA, raw).ok())
        .map(|n| {
            n.children
                .iter()
                .filter(|c| c.tag == "UserRole")
                .map(|c| c.text.clone())
                .collect()
        })
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or_else(|| ["system", "admin", "user"].map(String::from).to_vec());
    let mut out: Vec<Usuario> = Vec::new();
    for (i, grupo) in papeles.into_iter().enumerate() {
        let ya = |n: &str| out.iter().any(|u| u.nombre == n);
        let (nombre, contrasena) = match grupo.as_str() {
            "admin" if !ya(user) => (user.to_owned(), password.to_owned()),
            "system" if !ya("operador01") => ("operador01".to_owned(), CONTRASENA_NEUTRA.into()),
            "user" if !ya("invitado1") => ("invitado1".to_owned(), CONTRASENA_NEUTRA.into()),
            _ => (format!("usuario{i}"), CONTRASENA_NEUTRA.into()),
        };
        out.push(Usuario {
            nombre,
            contrasena,
            grupo,
        });
    }
    out
}

/// La respuesta de [`LISTA`]: por cada usuario, `Result`, `UserName` y
/// `UserRole` seguidos, sin elemento que los agrupe (como el router real).
pub(crate) fn lista(usuarios: &[Usuario]) -> XmlNode {
    let mut hijos = Vec::new();
    for u in usuarios {
        hijos.push(leaf("Result", "0"));
        hijos.push(leaf("UserName", &u.nombre));
        hijos.push(leaf("UserRole", &u.grupo));
    }
    XmlNode {
        tag: LISTA.to_owned(),
        text: String::new(),
        children: hijos,
    }
}

/// ¿Entra `nombre` con `contrasena`?
pub(crate) fn entra(usuarios: &[Usuario], nombre: &str, contrasena: &str) -> bool {
    usuarios
        .iter()
        .any(|u| u.nombre == nombre && u.contrasena == contrasena)
}
