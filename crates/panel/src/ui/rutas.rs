//! Las direcciones de las páginas, en inglés, y cómo se traducen sus
//! segmentos variables a los identificadores del panel (los de los temas,
//! los elementos y las áreas siguen siendo los de los catálogos: están en
//! las claves de traducción y en los TOML).
//!
//! Las direcciones de antes (`/ajustes/wifi/red-5`, `/historial`…) llevan a
//! las nuevas ([`ruta_nueva`]): los marcadores y los enlaces guardados
//! siguen valiendo.

use ajustes::Tema;

pub const SETUP: &str = "/setup";
pub const STATUS: &str = "/status";
pub const SETTINGS: &str = "/settings";
/// La foto de partida (cómo estaba el router al instalar el panel).
pub const BASELINE: &str = "/settings/baseline";
pub const IMPROVEMENTS: &str = "/improvements";
pub const HISTORY: &str = "/history";
pub const PANEL: &str = "/panel";
pub const ROUTER_CONNECTION: &str = "/router/connection";
pub const EXPLORER: &str = "/explorer";

/// Segmento de la dirección de cada tema de Ajustes.
const TEMAS: [(Tema, &str); 7] = [
    (Tema::Internet, "internet"),
    (Tema::Wifi, "wifi"),
    (Tema::RedLocal, "local-network"),
    (Tema::Puertos, "ports"),
    (Tema::Seguridad, "security"),
    (Tema::Telefono, "phone"),
    (Tema::Sistema, "system"),
];

/// Segmento de cada elemento de Ajustes (id del catálogo → dirección). Los
/// que no están aquí van tal cual.
const ELEMENTOS: [(&str, &str); 18] = [
    ("conexion", "connection"),
    ("dns-casa", "home-dns"),
    ("gestion-remota", "remote-management"),
    ("contrasena-router", "router-password"),
    ("cortafuegos", "firewall"),
    ("hora", "time"),
    ("diagnostico", "diagnostics"),
    ("registro", "log"),
    ("linea", "line"),
    ("llamadas", "calls"),
    ("servidores", "servers"),
    ("fax-y-modem", "fax-and-modem"),
    ("red-24", "network-24"),
    ("red-5", "network-5"),
    ("invitados", "guests"),
    // Las listas (su propia dirección abre una nueva).
    ("reglas", "rules"),
    ("reservas", "reservations"),
    ("dispositivos", "devices"),
];

/// Segmento de cada área de la Biblioteca (slug del catálogo → dirección).
/// Las que no están aquí van tal cual.
const AREAS: [(&str, &str); 5] = [
    ("lan_dhcp", "lan-dhcp"),
    ("cortafuegos", "firewall"),
    ("usuarios", "users"),
    ("sistema", "system"),
    ("ocultas", "hidden"),
];

fn a_url<'a>(tabla: &[(&str, &'static str)], id: &'a str) -> &'a str {
    tabla.iter().find(|(i, _)| *i == id).map_or(id, |(_, u)| u)
}

fn de_url<'a>(tabla: &[(&'static str, &str)], url: &'a str) -> &'a str {
    tabla
        .iter()
        .find(|(_, u)| *u == url)
        .map_or(url, |(i, _)| i)
}

/// Segmento de la dirección del tema `t`.
pub fn segmento_tema(t: Tema) -> &'static str {
    TEMAS
        .iter()
        .find(|(x, _)| *x == t)
        .map_or_else(|| t.slug(), |(_, u)| u)
}

/// El tema del segmento `url` de la dirección; `None` si no es ninguno.
pub fn tema_de_url(url: &str) -> Option<Tema> {
    TEMAS.iter().find(|(_, u)| *u == url).map(|(t, _)| *t)
}

/// `/settings/<tema>`.
pub fn tema(t: Tema) -> String {
    format!("{SETTINGS}/{}", segmento_tema(t))
}

/// `/settings/<tema>/<elemento>` (el id del elemento en el catálogo).
pub fn elemento(t: Tema, id: &str) -> String {
    format!("{}/{}", tema(t), a_url(&ELEMENTOS, id))
}

/// El id del elemento del segmento `url`.
pub fn elemento_de_url(url: &str) -> &str {
    de_url(&ELEMENTOS, url)
}

/// `/explorer/<área>` (el slug del área en el catálogo).
pub fn area(slug: &str) -> String {
    format!("{EXPLORER}/{}", a_url(&AREAS, slug))
}

/// El slug del área del segmento `url`.
pub fn area_de_url(url: &str) -> &str {
    de_url(&AREAS, url)
}

/// La dirección nueva de una de antes (sin la consulta); `None` si `ruta`
/// no es una dirección de antes.
pub fn ruta_nueva(ruta: &str) -> Option<String> {
    let partes: Vec<&str> = ruta.trim_end_matches('/').split('/').skip(1).collect();
    let nueva = match partes.as_slice() {
        ["instalar"] => SETUP.to_owned(),
        ["mejoras"] => IMPROVEMENTS.to_owned(),
        ["historial"] => HISTORY.to_owned(),
        ["router", "conexion"] => ROUTER_CONNECTION.to_owned(),
        // Una sección que no llegó a tener contenido: al Estado.
        ["recomendaciones"] | ["recomendaciones", "preferencias"] => "/".to_owned(),
        ["ajustes"] => SETTINGS.to_owned(),
        ["ajustes", "foto-de-partida"] => BASELINE.to_owned(),
        ["ajustes", t, resto @ ..] if resto.len() <= 1 => {
            let t = Tema::from_slug(t)?;
            match resto {
                [] => tema(t),
                [e] => elemento(t, e),
                _ => return None,
            }
        }
        ["explorador"] => EXPLORER.to_owned(),
        ["explorador", a, resto @ ..] if resto.len() <= 1 => {
            let mut r = area(a);
            for f in resto {
                r.push('/');
                r.push_str(f);
            }
            r
        }
        _ => return None,
    };
    Some(nueva)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_tema_tiene_su_segmento_y_vuelve() {
        for t in Tema::TODOS {
            assert_eq!(tema_de_url(segmento_tema(t)), Some(t), "{t:?}");
            assert!(segmento_tema(t).is_ascii());
        }
        assert_eq!(tema(Tema::RedLocal), "/settings/local-network");
        assert_eq!(tema_de_url("red_local"), None);
    }

    #[test]
    fn elementos_y_areas_van_y_vuelven() {
        assert_eq!(elemento(Tema::Wifi, "red-5"), "/settings/wifi/network-5");
        assert_eq!(elemento_de_url("network-5"), "red-5");
        assert_eq!(elemento(Tema::Puertos, "upnp"), "/settings/ports/upnp");
        assert_eq!(elemento_de_url("upnp"), "upnp");
        assert_eq!(elemento(Tema::Puertos, "reglas"), "/settings/ports/rules");
        // Una MAC (un dispositivo) va tal cual.
        assert_eq!(elemento_de_url("02-00-00-00-00-03"), "02-00-00-00-00-03");
        assert_eq!(area("cortafuegos"), "/explorer/firewall");
        assert_eq!(area_de_url("firewall"), "cortafuegos");
        assert_eq!(area_de_url("wifi"), "wifi");
    }

    #[test]
    fn las_direcciones_de_antes_llevan_a_las_nuevas() {
        let casos = [
            ("/instalar", Some("/setup")),
            ("/historial", Some("/history")),
            ("/historial/", Some("/history")),
            ("/mejoras", Some("/improvements")),
            ("/router/conexion", Some("/router/connection")),
            ("/ajustes", Some("/settings")),
            ("/ajustes/foto-de-partida", Some("/settings/baseline")),
            ("/ajustes/red_local", Some("/settings/local-network")),
            ("/ajustes/wifi/red-5", Some("/settings/wifi/network-5")),
            (
                "/ajustes/seguridad/cortafuegos",
                Some("/settings/security/firewall"),
            ),
            ("/explorador", Some("/explorer")),
            ("/explorador/cortafuegos", Some("/explorer/firewall")),
            (
                "/explorador/nat/cbGetNatConfig",
                Some("/explorer/nat/cbGetNatConfig"),
            ),
            ("/recomendaciones/preferencias", Some("/")),
            ("/ajustes/no-existe", None),
            ("/", None),
            ("/router", None),
            ("/settings/wifi", None),
            ("/api/get_topic", None),
        ];
        for (antes, despues) in casos {
            assert_eq!(ruta_nueva(antes).as_deref(), despues, "{antes}");
        }
    }
}
