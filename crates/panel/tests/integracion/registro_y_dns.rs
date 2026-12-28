//! Los dos ajustes de las mejoras contra `router-sim`: el registro del
//! sistema (sin envío remoto y sin `export`) y los DNS que el router reparte
//! a la red de casa (pool DHCP de id 0), con su ida, su vuelta y su recomendación.

use crate::comun::{
    Panel, PanelPrueba, aplicar_ajuste, elemento, leer, llamar, ok, preparar_ok as preparar,
};
use crate::pool_por_id::{CASA, del_pool, solo_el_pool_de_casa};
use serde_json::{Value, json};

/// Escribe en el simulador como lo haría el router (otro que no es el
/// panel) y olvida la caché de lecturas.
async fn escribir(p: &Panel, pagina: &str, funcion: &str, pares: &[(&str, &str)]) {
    p.state.hgu.write(pagina, funcion, pares).await.unwrap();
    p.state.lecturas.invalidar();
}

/// Elemento `nombre` de la lectura del registro en el simulador.
async fn del_registro(p: &Panel, nombre: &str) -> String {
    let n = p.state.hgu.call("cbGetSyslog", &[]).await.unwrap();
    elemento(&n, nombre).unwrap_or_else(|| panic!("falta {nombre}"))
}

/// Deshace el cambio `id` y espera a que quede aplicado.
async fn deshacer(p: &Panel, cookie: &str, id: i64) {
    let inverso = ok(p, "undo_setting", json!({ "cambio": id }), cookie).await;
    aplicar_ajuste(p, cookie, &inverso).await;
}

/// Elemento `id` de la página de un tema.
fn de_la_pagina<'a>(pagina: &'a Value, id: &str) -> &'a Value {
    pagina["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == id)
        .unwrap_or_else(|| panic!("falta el elemento {id}: {pagina}"))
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

#[tokio::test]
async fn registro_ida_y_vuelta() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    escribir(
        &p,
        "syslog.asp",
        "cbSetSyslog",
        &[("syslog_mode", "2"), ("remote_ip", "192.0.2.5")],
    )
    .await;
    let pagina = leer(&p, &cookie, "sistema").await;
    let e = de_la_pagina(&pagina, "registro");
    assert_eq!(e["interruptor"]["encendido"], true, "{e}");
    assert_eq!(e["recomendacion"]["valor"], "false", "{e}");

    let g = preparar(&p, &cookie, "sistema.registro", json!({ "envio": "false" })).await;
    let id = aplicar_ajuste(&p, &cookie, &g).await;
    assert_eq!(del_registro(&p, "syslog_mode").await, "0");
    let escrita = ultima_escritura(&p, "cbSetSyslog");
    assert!(
        escrita.iter().all(|(k, _)| k != "export"),
        "el panel nunca exporta el registro: {escrita:?}"
    );

    deshacer(&p, &cookie, id).await;
    assert_eq!(del_registro(&p, "syslog_mode").await, "2");
    assert!(
        ultima_escritura(&p, "cbSetSyslog")
            .iter()
            .all(|(k, _)| k != "export")
    );
}

/// Encender y apagar el registro (`syslog_enable`), como la casilla de
/// syslog.asp: el router con el registro apagado no anota nada.
#[tokio::test]
async fn registro_encendido_ida_y_vuelta() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    escribir(&p, "syslog.asp", "cbSetSyslog", &[("syslog_enable", "0")]).await;
    let pagina = leer(&p, &cookie, "sistema").await;
    let e = de_la_pagina(&pagina, "registro");
    assert!(
        e.to_string().contains("ajuste-sistema-registro-activado"),
        "{e}"
    );

    let g = preparar(
        &p,
        &cookie,
        "sistema.registro",
        json!({ "activado": "true" }),
    )
    .await;
    let id = aplicar_ajuste(&p, &cookie, &g).await;
    assert_eq!(del_registro(&p, "syslog_enable").await, "1");
    assert!(
        ultima_escritura(&p, "cbSetSyslog")
            .iter()
            .all(|(k, _)| k != "export")
    );
    deshacer(&p, &cookie, id).await;
    assert_eq!(del_registro(&p, "syslog_enable").await, "0");
}

/// Con un solo DNS (el secundario vacío), el deshacer lo deja vacío.
#[tokio::test]
async fn dns_casa_con_un_solo_dns_ida_y_vuelta() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    escribir(
        &p,
        "dhcp.asp",
        "cbSetDhcpv4ServerPool",
        &[("rtm_cfg_dhcpv4_svr_pool_id", "0"), ("ipv4_dns_addr_1", "")],
    )
    .await;
    let g = preparar(
        &p,
        &cookie,
        "red_local.dns_casa",
        json!({ "principal": "9.9.9.9", "secundario": "149.112.112.112" }),
    )
    .await;
    let id = aplicar_ajuste(&p, &cookie, &g).await;
    assert_eq!(
        del_pool(&p, CASA, "ipv4_dns_addr_1").await,
        "149.112.112.112"
    );
    deshacer(&p, &cookie, id).await;
    assert_eq!(del_pool(&p, CASA, "ipv4_dns_addr_1").await, "");
    assert_eq!(del_pool(&p, CASA, "ipv4_dns_addr_0").await, "192.168.1.1");
}

#[tokio::test]
async fn dns_casa_en_su_pagina() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let pagina = leer(&p, &cookie, "red_local").await;
    let e = de_la_pagina(&pagina, "dns-casa");
    let r = &e["recomendacion"];
    assert_eq!(
        (&r["ajuste"], &r["campo"], &r["valor"]),
        (
            &json!("red_local.dns_casa"),
            &json!("principal"),
            &json!("9.9.9.9")
        ),
        "{e}"
    );

    // Otro proveedor neutro (aceptado) vale como el recomendado.
    escribir(
        &p,
        "dhcp.asp",
        "cbSetDhcpv4ServerPool",
        &[
            ("rtm_cfg_dhcpv4_svr_pool_id", "0"),
            ("ipv4_dns_addr_0", "1.1.1.1"),
        ],
    )
    .await;
    let pagina = leer(&p, &cookie, "red_local").await;
    let e = de_la_pagina(&pagina, "dns-casa");
    assert!(e["recomendacion"].is_null(), "{e}");
}

/// El DNS secundario es opcional: se puede guardar vacío desde la tarjeta
/// (`preparar_elemento`, como el formulario), el router lo recibe vacío y el
/// deshacer lo devuelve.
#[tokio::test]
async fn dns_casa_secundario_vacio_se_guarda() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let g = ok(
        &p,
        "prepare_item",
        json!({ "peticiones": [{
            "ajuste": "red_local.dns_casa",
            "instancia": null,
            "borrar": false,
            "valores": { "principal": "192.168.1.70", "secundario": "" },
        }] }),
        &cookie,
    )
    .await;
    let id = aplicar_ajuste(&p, &cookie, &g).await;
    assert_eq!(del_pool(&p, CASA, "ipv4_dns_addr_0").await, "192.168.1.70");
    assert_eq!(del_pool(&p, CASA, "ipv4_dns_addr_1").await, "");
    let escrita = ultima_escritura(&p, "cbSetDhcpv4ServerPool");
    assert!(
        escrita
            .iter()
            .any(|(k, v)| k == "ipv4_dns_addr_1" && v.is_empty()),
        "{escrita:?}"
    );
    solo_el_pool_de_casa(&p);

    deshacer(&p, &cookie, id).await;
    assert_eq!(del_pool(&p, CASA, "ipv4_dns_addr_0").await, "192.168.1.1");
    assert_eq!(del_pool(&p, CASA, "ipv4_dns_addr_1").await, "192.168.1.1");
}

/// El principal sigue siendo obligatorio: vacío no se prepara.
#[tokio::test]
async fn dns_casa_principal_vacio_no_vale() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let (status, body) = llamar(
        &p,
        "prepare_item",
        json!({ "peticiones": [{
            "ajuste": "red_local.dns_casa",
            "instancia": null,
            "borrar": false,
            "valores": { "principal": "", "secundario": "" },
        }] }),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    assert!(p.sim.control.writes().is_empty());
}
