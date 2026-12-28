//! Expansión y traducción de los lotes del catálogo.

use ajustes::{
    CatalogoAjustes, Destino, PasoExpandido, clave_proveedor_dns, claves_de_lotes, expandir,
    lotes_del_campo,
};
use i18n::Idioma;
use std::{collections::BTreeSet, fs, path::PathBuf};

fn cargar() -> CatalogoAjustes {
    CatalogoAjustes::load().expect("ajustes y lotes legibles")
}

#[test]
fn lotes_del_catalogo_real() {
    let c = cargar();
    let dns = expandir(&c, c.paso("dns_casa").unwrap());
    assert_eq!(dns.len(), 1);
    assert_eq!(dns[0].elegir.as_deref(), Some("proveedor_dns"));
    let campos: Vec<&str> = dns[0].destinos.iter().map(|d| d.campo.as_str()).collect();
    assert_eq!(campos, ["principal", "secundario"]);
    assert!(
        dns[0]
            .destinos
            .iter()
            .all(|d| d.ajuste == "red_local.dns_casa")
    );
    let proveedor = c.eleccion("proveedor_dns").unwrap();
    // El principal de cada proveedor vale como el recomendado de los DNS de
    // casa: ninguno sale como un DNS desconocido.
    let principal = c
        .ajuste("red_local.dns_casa")
        .and_then(|a| a.campo("principal"))
        .unwrap();
    for o in &proveedor.opciones {
        let ip = &o.valores["principal"];
        assert!(
            principal.recomendado.as_ref() == Some(ip) || principal.aceptados.contains(ip),
            "{}: {ip} no es aceptado",
            o.id
        );
    }
    assert_eq!(
        lotes_del_campo(&c, "sistema.registro", "envio"),
        ["seguridad", "privacidad"]
    );
    assert_eq!(
        lotes_del_campo(&c, "red_local.dns_casa", "principal"),
        ["privacidad"]
    );
    let wps = expandir(&c, c.paso("wps").unwrap());
    assert_eq!(
        wps.iter().map(PasoExpandido::clave).collect::<Vec<_>>(),
        ["wps@red-24", "wps@red-5", "wps@invitados"]
    );
    assert_eq!(
        wps[2].destinos,
        [Destino {
            ajuste: "wifi.invitados".into(),
            campo: "wps".into(),
            valor: Some("false".into())
        }]
    );
    assert_eq!(
        lotes_del_campo(&c, "seguridad.gestion_remota", "activa"),
        ["seguridad", "privacidad"]
    );
    assert_eq!(lotes_del_campo(&c, "wifi.red_24", "wps"), ["seguridad"]);
    assert!(lotes_del_campo(&c, "wifi.red_24_avanzado", "aislamiento").is_empty());
    assert!(c.paso("hora_neutra").unwrap().opcional);
}

/// «Apagar la línea de voz» va suelta, con su aviso: ningún lote apaga el
/// teléfono por internet (dejaría sin fijo a quien lo usa).
#[test]
fn apagar_voz_fuera_de_los_lotes() {
    let c = cargar();
    assert!(lotes_del_campo(&c, "telefono.sip_oculto", "activo").is_empty());
}
/// Claves de los mensajes de `mejoras.ftl` en `idioma`.
fn claves_de_mejoras(idioma: Idioma) -> Vec<String> {
    let ruta = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../i18n/locales"))
        .join(idioma.codigo())
        .join("mejoras.ftl");
    fs::read_to_string(&ruta)
        .unwrap_or_else(|e| panic!("{}: {e}", ruta.display()))
        .lines()
        .filter(|l| !l.starts_with([' ', '\t', '#']) && !l.trim().is_empty())
        .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim().to_owned()))
        .collect()
}

/// Cada texto que piden los lotes existe en los dos idiomas, y `mejoras.ftl`
/// no trae textos de lotes, pasos, avisos o consejos que nadie pide.
#[test]
fn claves_de_lotes_en_los_dos_idiomas() {
    const ESTADOS_DE_PASO: [&str; 6] = [
        "mejoras-paso-estado-hecho",
        "mejoras-paso-estado-pendiente",
        "mejoras-paso-estado-sin-leer",
        "mejoras-paso-estado-no-aplica",
        "mejoras-paso-estado-dns-propios",
        "mejoras-paso-estado-dns-solo-principal",
    ];
    let c = cargar();
    let claves: BTreeSet<String> = claves_de_lotes(&c).into_iter().collect();
    assert!(
        claves.contains("mejoras-lote-seguridad-titulo"),
        "{claves:?}"
    );
    assert!(claves.contains("mejoras-aviso-tr069"), "{claves:?}");
    // El nombre y la nota de cada proveedor de DNS.
    for o in &c.eleccion("proveedor_dns").unwrap().opciones {
        let k = clave_proveedor_dns(&o.id);
        assert!(claves.contains(&format!("{k}-desc")), "{k}: {claves:?}");
        assert!(claves.contains(&k), "{k}: {claves:?}");
    }
    let de_lotes = [
        "mejoras-lote-",
        "mejoras-paso-",
        "mejoras-aviso-",
        "mejoras-consejo-",
    ];
    for idioma in Idioma::TODOS {
        let faltan: Vec<&String> = claves.iter().filter(|k| !i18n::existe(idioma, k)).collect();
        assert!(faltan.is_empty(), "faltan en {idioma:?}: {faltan:#?}");
        let sobran: Vec<String> = claves_de_mejoras(idioma)
            .into_iter()
            // Los estados de un paso son de la página, no pasos del catálogo.
            .filter(|k| !ESTADOS_DE_PASO.contains(&k.as_str()))
            .filter(|k| de_lotes.iter().any(|p| k.starts_with(p)) && !claves.contains(k))
            .collect();
        assert!(sobran.is_empty(), "sobran en {idioma:?}: {sobran:#?}");
    }
}
