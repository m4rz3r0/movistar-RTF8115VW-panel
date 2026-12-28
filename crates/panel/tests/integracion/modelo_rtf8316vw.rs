//! El RTF8316VW contra `router-sim` con su variante de fixtures
//! (`fixtures-variantes/rtf8316vw`: el resumen, los ALG, el registro y el
//! espejo de puerto como los da ese modelo): lo que su web manda con otro
//! nombre, con otros valores o no manda viaja así (`en` del catálogo de
//! funciones), y el panel lo lee y lo enseña con sus nombres de siempre.
//!
//! Con todo habilitado, como el resto de las pruebas contra el simulador:
//! que una escritura esté comprobada en el router real lo dice
//! `comprobada_en`, no esto.

use crate::comun::{
    Panel, PanelPrueba, aplicar, aplicar_ajuste, elemento, esperar_final, esperar_libre, leer,
    llamar, ok, variante,
};
use panel::instancia;
use serde_json::{Value, json};

const MODELO: &str = "RTF8316VW";
const FIRMWARE: &str = "GL_g1.18_R8316_V2.19";

/// Panel con gestor contra el simulador que hace de RTF8316VW, con el
/// modelo ya leído (como tras el primer sondeo).
async fn panel_8316(todo: bool) -> (Panel, String) {
    let (p, cookie) = PanelPrueba::nuevo()
        .capa(&variante("rtf8316vw"))
        .config(move |c| c.habilitar_todo = todo)
        .arrancar_con_gestor()
        .await;
    let probado = instancia::fijar_modo_firmware(&p.state.db, &p.state.catalogo, MODELO, FIRMWARE)
        .await
        .unwrap();
    assert!(probado);
    (p, cookie)
}

/// Prepara `valores` en `ajuste` (200) y devuelve el resumen.
async fn preparar(p: &Panel, cookie: &str, ajuste: &str, valores: Value) -> Value {
    let (status, body) = llamar(
        p,
        "prepare_setting",
        json!({ "p": { "ajuste": ajuste, "instancia": null, "borrar": false, "valores": valores } }),
        Some(cookie),
    )
    .await;
    assert_eq!(status, 200, "preparar {ajuste}: {body}");
    serde_json::from_str(&body).unwrap()
}

/// Parámetros de la última escritura de `funcion` en el simulador.
fn ultima_escritura(p: &Panel, funcion: &str) -> Vec<(String, String)> {
    p.sim
        .control
        .writes()
        .into_iter()
        .rev()
        .find(|(f, _)| f == funcion)
        .map(|(_, ps)| ps)
        .unwrap_or_else(|| panic!("ninguna escritura de {funcion}"))
}

fn valor<'a>(ps: &'a [(String, String)], k: &str) -> Option<&'a str> {
    ps.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

/// Campo `campo` del ajuste `ajuste` en la página de un tema.
fn campo_de<'a>(pagina: &'a Value, ajuste: &str, campo: &str) -> &'a Value {
    pagina["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|e| e["ajustes"].as_array().unwrap())
        .filter(|a| a["id"] == ajuste)
        .flat_map(|a| a["campos"].as_array().unwrap())
        .find(|c| c["id"] == campo)
        .unwrap_or_else(|| panic!("falta {ajuste}.{campo}: {pagina}"))
}

/// Elemento `nombre` de la lectura `lectura` en el simulador.
async fn del_router(p: &Panel, lectura: &str, nombre: &str) -> Option<String> {
    let n = p.state.hgu.call(lectura, &[]).await.unwrap();
    elemento(&n, nombre)
}

/// El servidor del registro remoto va como `remote_svr`, que es como lo
/// manda la web del RTF8316VW y como lo da su lectura; el panel lo sigue
/// llamando por su nombre de siempre y lo enseña en la página.
#[tokio::test]
async fn el_registro_remoto_va_con_el_nombre_de_su_web() {
    let (p, cookie) = panel_8316(true).await;
    assert_eq!(del_router(&p, "cbGetSyslog", "remote_ip").await, None);
    let g = preparar(
        &p,
        &cookie,
        "sistema.registro",
        json!({ "envio": "true", "servidor": "192.0.2.10" }),
    )
    .await;
    aplicar_ajuste(&p, &cookie, &g).await;
    let escrita = ultima_escritura(&p, "cbSetSyslog");
    assert_eq!(
        valor(&escrita, "remote_svr"),
        Some("192.0.2.10"),
        "{escrita:?}"
    );
    assert_eq!(valor(&escrita, "remote_ip"), None, "{escrita:?}");
    assert_eq!(valor(&escrita, "syslog_mode"), Some("2"), "{escrita:?}");
    assert_eq!(
        del_router(&p, "cbGetSyslog", "remote_svr").await.as_deref(),
        Some("192.0.2.10")
    );
    let pagina = leer(&p, &cookie, "sistema").await;
    let servidor = campo_de(&pagina, "sistema.registro", "servidor");
    assert_eq!(
        servidor["valor"],
        json!({ "Texto": "192.0.2.10" }),
        "{servidor}"
    );
}

/// En el RTF8316VW el servidor del registro no se puede dejar vacío: su
/// web no lo deja y el router, aunque responde que sí, se queda con el que
/// tenía (comprobado en el router real). Pedirlo vacío es un error; al
/// deshacer un cambio que lo puso, se vuelve sin tocarlo y no falla.
#[tokio::test]
async fn el_servidor_del_registro_no_se_vacia() {
    let (p, cookie) = panel_8316(true).await;
    let g = preparar(
        &p,
        &cookie,
        "sistema.registro",
        json!({ "envio": "true", "servidor": "192.0.2.10" }),
    )
    .await;
    let id = aplicar_ajuste(&p, &cookie, &g).await;
    // Vaciarlo a propósito: no.
    let (status, body) = llamar(
        &p,
        "prepare_setting",
        json!({ "p": { "ajuste": "sistema.registro", "instancia": null, "borrar": false,
            "valores": { "envio": "false", "servidor": "" } } }),
        Some(&cookie),
    )
    .await;
    assert_ne!(status, 200, "{body}");
    assert!(body.contains("no se puede dejar vacío"), "{body}");
    // Deshacer: el envío vuelve a apagarse; el servidor se queda.
    let inverso = ok(&p, "undo_setting", json!({ "cambio": id }), &cookie).await;
    aplicar_ajuste(&p, &cookie, &inverso).await;
    let escrita = ultima_escritura(&p, "cbSetSyslog");
    assert_eq!(valor(&escrita, "syslog_mode"), Some("0"), "{escrita:?}");
    assert_eq!(
        valor(&escrita, "remote_svr"),
        Some("192.0.2.10"),
        "{escrita:?}"
    );
}

/// NTP: el formulario del RTF8316VW lleva además `ntp_type`, que el panel
/// reenvía como lo lee; en el RTF8115VW no va.
#[tokio::test]
async fn ntp_lleva_su_tipo_en_el_8316() {
    let (p, cookie) = panel_8316(true).await;
    let g = preparar(
        &p,
        &cookie,
        "sistema.hora",
        json!({ "servidor_2": "hora.otro.example" }),
    )
    .await;
    aplicar_ajuste(&p, &cookie, &g).await;
    let escrita = ultima_escritura(&p, "cbSetTimeNtp");
    assert_eq!(valor(&escrita, "ntp_type"), Some("0"), "{escrita:?}");
    assert_eq!(
        valor(&escrita, "ntp_svr_2"),
        Some("hora.otro.example"),
        "{escrita:?}"
    );

    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let g = preparar(
        &p,
        &cookie,
        "sistema.hora",
        json!({ "servidor_2": "hora.otro.example" }),
    )
    .await;
    aplicar_ajuste(&p, &cookie, &g).await;
    let escrita = ultima_escritura(&p, "cbSetTimeNtp");
    assert_eq!(valor(&escrita, "ntp_type"), None, "{escrita:?}");
}

/// WiFi en el RTF8316VW: la radio y cada red van como los formularios de su
/// web. La radio no lleva lo que su formulario no tiene (velocidad b/g,
/// flujos, SCS, CAC, QHop, roaming) y lleva lo suyo (MLO, OBSS, red única)
/// como lo lee; la red no lleva el cifrado ni las claves WEP y lleva su PMF.
#[tokio::test]
async fn la_wifi_va_como_su_web() {
    let (p, cookie) = panel_8316(true).await;
    let g = preparar(&p, &cookie, "wifi.radio_24", json!({ "canal": "canal_6" })).await;
    aplicar_ajuste(&p, &cookie, &g).await;
    let radio = ultima_escritura(&p, "cbSetWifi");
    assert_eq!(valor(&radio, "adm_channel"), Some("6"), "{radio:?}");
    for fuera in [
        "wifi_bg_rate",
        "spatial_streams",
        "scs",
        "wifi_off_cac",
        "qhop",
        "roaming_adm_state",
        "roaming_role",
    ] {
        assert_eq!(valor(&radio, fuera), None, "{fuera}: {radio:?}");
    }
    assert_eq!(valor(&radio, "mld_group"), Some("1"), "{radio:?}");
    assert_eq!(valor(&radio, "obss_coexistence"), Some("1"), "{radio:?}");
    assert_eq!(
        valor(&radio, "wifi_unique_ssid_adm_state"),
        Some("0"),
        "{radio:?}"
    );
    assert!(valor(&radio, "country_code").is_some(), "{radio:?}");

    let g = preparar(&p, &cookie, "wifi.red_5", json!({ "nombre": "otra-red" })).await;
    aplicar_ajuste(&p, &cookie, &g).await;
    let red = ultima_escritura(&p, "cbSetWifiAccPt");
    assert_eq!(valor(&red, "ssid"), Some("otra-red"), "{red:?}");
    for fuera in [
        "encryption",
        "wep_key_idx",
        "wep_key1_data",
        "wep_key4_data",
    ] {
        assert_eq!(valor(&red, fuera), None, "{fuera}: {red:?}");
    }
    assert!(valor(&red, "wifi_pmf").is_some(), "{red:?}");
}

/// En el RTF8115VW, nada de eso cambia: lo suyo va y lo del RTF8316VW no.
#[tokio::test]
async fn la_wifi_del_8115_sigue_igual() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let g = preparar(&p, &cookie, "wifi.radio_24", json!({ "canal": "canal_6" })).await;
    aplicar_ajuste(&p, &cookie, &g).await;
    let radio = ultima_escritura(&p, "cbSetWifi");
    assert!(valor(&radio, "qhop").is_some(), "{radio:?}");
    assert_eq!(valor(&radio, "mld_group"), None, "{radio:?}");
    let g = preparar(&p, &cookie, "wifi.red_5", json!({ "nombre": "otra-red" })).await;
    aplicar_ajuste(&p, &cookie, &g).await;
    let red = ultima_escritura(&p, "cbSetWifiAccPt");
    assert!(valor(&red, "encryption").is_some(), "{red:?}");
    assert_eq!(valor(&red, "wifi_pmf"), None, "{red:?}");
}

/// El puerto del espejo va como `mirror_port` y con el número del puerto
/// (el 3.º es 3, no 4 como la máscara del RTF8115VW; el 4.º, 4 y no 8), y
/// lo leído vuelve a ser el mismo puerto en la página.
#[tokio::test]
async fn el_puerto_del_espejo_va_con_su_nombre_y_su_numero() {
    let (p, cookie) = panel_8316(true).await;
    for (clave, numero) in [("puerto_3", "3"), ("puerto_4", "4"), ("puerto_1", "1")] {
        let g = preparar(
            &p,
            &cookie,
            "sistema.diagnostico",
            json!({ "espejo": "true", "puerto": clave }),
        )
        .await;
        aplicar_ajuste(&p, &cookie, &g).await;
        let escrita = ultima_escritura(&p, "cbSetDiagConfig");
        assert_eq!(valor(&escrita, "mirror_port"), Some(numero), "{escrita:?}");
        assert_eq!(valor(&escrita, "dst_lan_port"), None, "{escrita:?}");
        assert_eq!(
            del_router(&p, "cbGetDiagConfig", "mirror_port")
                .await
                .as_deref(),
            Some(numero)
        );
        let pagina = leer(&p, &cookie, "sistema").await;
        let puerto = campo_de(&pagina, "sistema.diagnostico", "puerto");
        assert_eq!(puerto["valor"], json!({ "Opcion": clave }), "{puerto}");
    }
}

/// La web del RTF8316VW no manda la descripción de una regla de puertos:
/// no viaja (ni la pedida ni la leída) y tampoco se comprueba después; lo
/// demás del cambio se aplica.
#[tokio::test]
async fn la_descripcion_de_una_regla_de_puertos_no_viaja() {
    let (p, cookie) = panel_8316(true).await;
    let id = aplicar(
        &p,
        &cookie,
        json!({ "funcion": "cbSetNatPortMapping", "instancia": "0",
            "valores": [["desc", "otra"], ["adm_state", "0"]], "borrar": false }),
    )
    .await;
    let c = esperar_final(&p, &cookie, id).await;
    assert_eq!(c["estado"], "Aplicado", "{c}");
    esperar_libre(&p).await;
    let escrita = ultima_escritura(&p, "cbSetNatPortMapping");
    assert_eq!(valor(&escrita, "desc"), None, "{escrita:?}");
    assert_eq!(valor(&escrita, "adm_state"), Some("0"), "{escrita:?}");
    assert_eq!(
        valor(&escrita, "nat_port_mapping_id"),
        Some("0"),
        "{escrita:?}"
    );
}

/// Sin habilitarlo todo, como en producción: los ALG (comprobados en el
/// RTF8316VW) se escriben con su lectura de hojas sueltas, la página dice
/// que el modelo está comprobado a medias y lo que no está comprobado en él
/// (IPv6 de la red de casa) no se manda.
#[tokio::test]
async fn lo_comprobado_se_escribe_y_la_pagina_dice_cuanto() {
    let (p, cookie) = panel_8316(false).await;
    let id = aplicar(
        &p,
        &cookie,
        json!({ "funcion": "cbSetNatConfig", "instancia": null,
            "valores": [["ftp_enable", "1"]], "borrar": false }),
    )
    .await;
    let c = esperar_final(&p, &cookie, id).await;
    assert_eq!(c["estado"], "Aplicado", "{c}");
    esperar_libre(&p).await;
    assert_eq!(
        del_router(&p, "cbGetNatConfig", "ftp_enable")
            .await
            .as_deref(),
        Some("1")
    );
    let pagina = leer(&p, &cookie, "sistema").await;
    let parcial = &pagina["modelo_parcial"];
    assert_eq!(parcial["modelo"], MODELO, "{parcial}");
    assert_eq!(parcial["comprobadas"], 7, "{parcial}");
    assert!(parcial["total"].as_u64().unwrap() > 7, "{parcial}");
    // El registro, comprobado en este modelo, se cambia.
    let servidor = campo_de(&pagina, "sistema.registro", "servidor");
    assert!(servidor["solo_lectura"].is_null(), "{servidor}");
    // IPv6 de la red de casa se ve, pero no se cambia: sin comprobar en
    // este modelo.
    let red = leer(&p, &cookie, "red_local").await;
    let ipv6 = campo_de(&red, "red_local.ipv6", "ipv6");
    assert_eq!(ipv6["solo_lectura"], "funcion-sin-comprobar", "{ipv6}");
    let (status, body) = llamar(
        &p,
        "prepare_setting",
        json!({ "p": { "ajuste": "red_local.ipv6", "instancia": null, "borrar": false,
            "valores": { "ipv6": "true" } } }),
        Some(&cookie),
    )
    .await;
    assert_ne!(status, 200, "{body}");
    assert!(
        p.sim
            .control
            .writes()
            .iter()
            .all(|(f, _)| f == "cbSetNatConfig"),
        "solo los ALG"
    );
}

/// En el modelo de partida la página no dice nada de un modelo a medias.
#[tokio::test]
async fn en_el_modelo_de_partida_no_hay_aviso() {
    let (p, cookie) = PanelPrueba::nuevo()
        .config(|c| c.habilitar_todo = false)
        .arrancar_con_gestor()
        .await;
    let pagina = leer(&p, &cookie, "sistema").await;
    assert!(pagina["modelo_parcial"].is_null(), "{pagina}");
}
