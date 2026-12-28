//! El catálogo de ajustes compilado: cuadra con el de funciones, tiene todos
//! sus textos en los dos idiomas (y ninguno de sobra) y trae los ajustes que
//! usan las páginas por tema.

use ajustes::{
    CatalogoAjustes, ClaseFuente, Respaldo, claves_de_elementos, claves_requeridas, comprobar,
    prefijo_i18n,
};
use catalogo::{Catalogo, Tipo, mask::Mascara};
use i18n::Idioma;
use std::{collections::BTreeSet, fs, path::PathBuf};

fn cargar() -> CatalogoAjustes {
    CatalogoAjustes::load().expect("ajustes/*.toml legibles")
}

#[test]
fn catalogo_real_sin_fallos() {
    let fallos = comprobar(
        &cargar(),
        &Catalogo::load().unwrap(),
        &Mascara::load().unwrap(),
    );
    assert!(fallos.is_empty(), "{fallos:#?}");
}

/// Ficheros `.ftl` de `idioma` cuyo nombre (sin `.ftl`) cumple `cumple`.
fn ficheros_ftl(idioma: &str, cumple: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let dir = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../i18n/locales")).join(idioma);
    let mut rutas: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.extension().is_some_and(|x| x == "ftl")
                && p.file_stem().is_some_and(|s| cumple(&s.to_string_lossy()))
        })
        .collect();
    rutas.sort();
    rutas
}

/// Ficheros `ajustes-<tema>.ftl` de `idioma`.
fn ficheros_de_ajustes(idioma: &str) -> Vec<PathBuf> {
    ficheros_ftl(idioma, |s| s.starts_with("ajustes-"))
}

/// Claves de los mensajes de un `.ftl` (líneas `clave = …` sin sangría).
fn claves_del_fichero(ruta: &PathBuf) -> Vec<String> {
    fs::read_to_string(ruta)
        .unwrap_or_else(|e| panic!("{}: {e}", ruta.display()))
        .lines()
        .filter(|l| !l.starts_with([' ', '\t', '#']) && !l.trim().is_empty())
        .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim().to_owned()))
        .collect()
}

#[test]
fn claves_i18n_completas_en_los_dos_sentidos() {
    let c = cargar();
    let requeridas: BTreeSet<String> = c.todos().iter().flat_map(claves_requeridas).collect();
    for idioma in Idioma::TODOS {
        // Todo lo que pide el catálogo existe en el idioma.
        let faltan: Vec<&String> = requeridas
            .iter()
            .filter(|k| !i18n::existe(idioma, k))
            .collect();
        assert!(faltan.is_empty(), "faltan en {idioma:?}: {faltan:#?}");
        // Y sus ficheros de ajustes no traen claves que nadie pide
        // (incluidos los avisos y efectos propios de cada tema).
        let rutas = ficheros_de_ajustes(idioma.codigo());
        assert!(
            !rutas.is_empty(),
            "sin ficheros ajustes-*.ftl en {idioma:?}"
        );
        for ruta in rutas {
            let sobran: Vec<String> = claves_del_fichero(&ruta)
                .into_iter()
                .filter(|k| !requeridas.contains(k))
                .collect();
            assert!(sobran.is_empty(), "{}: sobran {sobran:#?}", ruta.display());
        }
    }
}

/// El reparto de direcciones y su DNS avisan antes de aplicarse: la vigilancia no
/// ve que los dispositivos se quedan sin red al renovar la dirección.
#[test]
fn lo_que_reparte_el_router_avisa() {
    let c = cargar();
    let mut ids = Vec::new();
    for a in c.todos() {
        let escribe = |f: &str| f == "cbSetDhcpv4ServerPool";
        if a.campos
            .iter()
            .any(|c| c.escribible().is_some_and(|e| escribe(&e.funcion)))
        {
            assert!(a.efecto.is_some(), "{} sin efecto", a.id);
            ids.push(a.id.as_str());
        }
    }
    assert_eq!(ids, ["red_local.dhcp", "red_local.dns_casa"]);
}

/// Encender o apagar una red o una radio dice «Encendida» y «Apagada», no
/// «Sí» y «No»: sus textos de valor los pide el catálogo.
#[test]
fn encendida_y_apagada_con_sus_textos() {
    let c = cargar();
    for (ajuste, campo) in [
        ("wifi.red_24", "activa"),
        ("wifi.red_5", "activa"),
        ("wifi.invitados", "activa"),
        ("wifi.radio_24", "encendida"),
        ("wifi.radio_5", "encendida"),
    ] {
        let a = c.ajuste(ajuste).unwrap();
        assert!(a.campo(campo).unwrap().textos_valor, "{ajuste}.{campo}");
        let claves = claves_requeridas(a);
        let p = prefijo_i18n(a);
        for v in ["true", "false"] {
            assert!(
                claves.contains(&format!("{p}-{campo}-{v}")),
                "{ajuste}: {claves:?}"
            );
        }
    }
}

/// Los papeles de los elementos y los botones de las acciones tienen su
/// texto en los dos idiomas.
#[test]
fn claves_de_elementos_en_los_dos_idiomas() {
    let claves = claves_de_elementos(&cargar());
    assert!(
        claves.contains(&"ajustes-accion-quitar_wps".to_owned()),
        "{claves:?}"
    );
    assert!(
        claves.contains(&"ajuste-accion-quitar_wps-titulo".to_owned()),
        "{claves:?}"
    );
    for idioma in Idioma::TODOS {
        let faltan: Vec<&String> = claves.iter().filter(|k| !i18n::existe(idioma, k)).collect();
        assert!(faltan.is_empty(), "faltan en {idioma:?}: {faltan:#?}");
    }
}

/// La contraseña de la línea de voz: el router la da vacía al leerla, así
/// que el catálogo de funciones la marca como tapada y solo se escribe
/// pidiéndola (un campo `secreto` en cada ajuste que reenvía la línea). Sin
/// valor anterior de verdad, la reversión y el deshacer la omiten (lo
/// comprueba el gestor).
#[test]
fn contrasena_de_la_voz_solo_pedida() {
    let c = cargar();
    let f = catalogo::Catalogo::load().unwrap();
    let p = f
        .funcion("cbSetVoiceLine")
        .and_then(|f| f.parametro("auth_password"))
        .unwrap();
    assert!(p.tapado, "auth_password tiene que ir marcado como tapado");
    let editables: Vec<String> = c
        .todos()
        .iter()
        .flat_map(|a| a.campos.iter().map(move |x| (a, x)))
        .filter(|(_, x)| {
            x.escribible()
                .is_some_and(|e| e.funcion == "cbSetVoiceLine" && e.parametro == "auth_password")
        })
        .inspect(|(a, x)| assert_eq!(x.tipo, ajustes::TipoCampo::Secreto, "{}.{}", a.id, x.id))
        .map(|(a, x)| format!("{}.{}", a.id, x.id))
        .collect();
    assert_eq!(
        editables,
        [
            "telefono.linea.contrasena",
            "telefono.linea_oculto.contrasena"
        ]
    );
}

/// Cada función de escritura que no está bloqueada en el catálogo de
/// funciones la escribe algún campo o está en `excluidas.toml` con su motivo.
/// Las acciones (reinicio, guardado…) irán con los prestablecidos.
#[test]
fn cobertura_de_escrituras() {
    let c = cargar();
    let f = Catalogo::load().unwrap();
    let cubiertas: BTreeSet<&str> = c
        .todos()
        .iter()
        .flat_map(|a| &a.campos)
        .filter_map(|x| x.escribe.as_ref())
        .map(|e| e.funcion.as_str())
        .chain(c.excluidas().iter().map(|e| e.funcion.as_str()))
        .collect();
    let faltan: Vec<&str> = f
        .todas()
        .iter()
        .filter(|x| x.tipo == Tipo::Escritura && x.bloqueada.is_none())
        .map(|x| x.name.as_str())
        .filter(|n| !cubiertas.contains(n))
        .collect();
    assert!(
        faltan.is_empty(),
        "escrituras sin ajuste ni excluida: {faltan:#?}"
    );
}

#[test]
fn textos_de_fuentes_en_los_dos_idiomas() {
    let claves: Vec<String> = ClaseFuente::TODAS
        .iter()
        .map(|c| c.clave())
        .chain(Respaldo::TODOS.iter().map(|r| r.clave()))
        .chain(["fuentes-titulo".to_owned(), "fuentes-consultada".to_owned()])
        .collect();
    for idioma in Idioma::TODOS {
        let faltan: Vec<&String> = claves.iter().filter(|k| !i18n::existe(idioma, k)).collect();
        assert!(faltan.is_empty(), "{idioma:?}: {faltan:?}");
    }
}

/// Los estados habituales de TR-104 de la línea y de la llamada tienen su
/// texto: tras apagar la voz o durante una llamada no sale inglés crudo.
#[test]
fn estados_de_voz_traducidos() {
    let c = cargar();
    let valores = |campo: &str| -> BTreeSet<String> {
        c.ajuste("telefono.linea")
            .and_then(|a| a.campo(campo))
            .unwrap_or_else(|| panic!("falta telefono.linea.{campo}"))
            .opciones
            .iter()
            .map(|o| o.valor.clone())
            .collect()
    };
    let linea = valores("en_servicio");
    for v in [
        "Up",
        "Disabled",
        "Initializing",
        "Registering",
        "Unregistering",
        "Error",
        "Testing",
        "Quiescent",
    ] {
        assert!(linea.contains(v), "en_servicio sin {v}: {linea:?}");
    }
    let llamada = valores("llamada");
    for v in [
        "Idle",
        "Calling",
        "Ringing",
        "Connecting",
        "InCall",
        "Hold",
        "Disconnecting",
    ] {
        assert!(llamada.contains(v), "llamada sin {v}: {llamada:?}");
    }
}

/// El RTF8316VW da la fibra, el registro remoto y el espejo de puerto con
/// otros nombres: se leen con los de `lee`, y lo que trae `lee` manda.
#[test]
fn nombres_del_rtf8316vw_se_leen_como_los_del_8115() {
    let c = cargar();
    let leidos = |pares: &[(&str, &str)]| -> std::collections::BTreeMap<String, String> {
        pares
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    };
    let fibra = c.ajuste("internet.fibra").expect("internet.fibra");
    let mut l = leidos(&[
        ("OnuStatus", "5"),
        ("OnuSerialNumber", "serie-de-prueba"),
        ("OnuAsciiPassword", "clave-de-prueba"),
        ("OnuHexPassword", "636c617665"),
    ]);
    fibra.con_nombres_de_otros_modelos(&mut l);
    assert_eq!(l["Opstatus"], "5");
    assert_eq!(l["GponSerialNumber"], "serie-de-prueba");
    assert_eq!(l["Password"], "clave-de-prueba");

    let mut l = leidos(&[("Opstatus", "1"), ("OnuStatus", "5")]);
    fibra.con_nombres_de_otros_modelos(&mut l);
    assert_eq!(l["Opstatus"], "1", "lo que trae `lee` manda");

    for (ajuste, nuevo, viejo, valor) in [
        ("sistema.registro", "remote_svr", "remote_ip", "192.0.2.7"),
        ("sistema.diagnostico", "mirror_port", "dst_lan_port", "2"),
    ] {
        let Some(a) = c.ajuste(ajuste) else {
            panic!("falta el ajuste {ajuste}");
        };
        let mut l = leidos(&[(nuevo, valor)]);
        a.con_nombres_de_otros_modelos(&mut l);
        assert_eq!(l.get(viejo).map(String::as_str), Some(valor), "{ajuste}");
    }
}

/// La seguridad WPA2/WPA3 y el modo WiFi 7 del RTF8316VW se reconocen al leer
/// (sin mirar el cifrado que los acompaña), pero no se escriben.
#[test]
fn valores_del_rtf8316vw_se_ven_pero_no_se_escriben() {
    let c = cargar();
    let leidos = |pares: &[(&str, &str)]| -> std::collections::BTreeMap<String, String> {
        pares
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    };
    for red in ["wifi.red_24", "wifi.red_5", "wifi.invitados"] {
        let seguridad = c.ajuste(red).and_then(|a| a.campo("seguridad")).expect(red);
        for (auth, enc, clave) in [
            ("11", "4", "wpa2_wpa3"),
            ("10", "9", "wpa3"),
            ("8", "", "owe"),
        ] {
            assert_eq!(
                ajustes::a_legible(
                    seguridad,
                    &leidos(&[("authentication", auth), ("encryption", enc)])
                ),
                ajustes::ValorLegible::Opcion(clave.into()),
                "{red} {clave}"
            );
            assert_eq!(
                ajustes::a_router(seguridad, clave),
                Err(ajustes::ErrorValor::SoloLectura),
                "{red} {clave}"
            );
        }
        assert!(ajustes::a_router(seguridad, "wpa2").is_ok(), "{red}");
    }
    let modo = c
        .ajuste("wifi.radio_24_avanzado")
        .and_then(|a| a.campo("modo"))
        .expect("modo 2,4");
    assert_eq!(
        ajustes::a_legible(modo, &leidos(&[("standard", "110")])),
        ajustes::ValorLegible::Opcion("be".into())
    );
    assert_eq!(
        ajustes::a_router(modo, "be"),
        Err(ajustes::ErrorValor::SoloLectura)
    );
}
