//! «Red visible» (`ssid_hide`): el router la toma por presencia, como la
//! casilla sin `value` de la web. Visible no se manda; oculta va como `on`.
//! Reproduce lo visto en el router real el 2026-11-08 en la red de 5 GHz.

use super::*;

const AP: &str = "cbSetWifiAccPt";

/// Última escritura de un punto de acceso que recibió el simulador.
fn ultima_escritura(p: &Panel) -> Vec<(String, String)> {
    p.sim
        .control
        .writes()
        .into_iter()
        .rev()
        .find(|(n, _)| n == AP)
        .map(|(_, ps)| ps)
        .expect("ninguna escritura del punto de acceso")
}

fn sin_ssid_hide(ps: &[(String, String)]) {
    assert!(ps.iter().all(|(k, _)| k != "ssid_hide"), "{ps:?}");
}

/// Encender la red, cambiar el nombre y apagar WPS de una vez no la oculta:
/// el panel mandaba `ssid_hide=0` (lo leído) y, sin WPS, el router la
/// ocultaba sin que el resumen ni el aviso lo dijeran.
#[tokio::test]
async fn encender_renombrar_y_quitar_wps_deja_la_red_visible() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    // Como en el router: apagada, visible y con WPS.
    assert_eq!(del_punto_de_acceso(&p, "1", "adm_state").await, "0");
    assert_eq!(del_punto_de_acceso(&p, "1", "ssid_hide").await, "0");
    assert_eq!(del_punto_de_acceso(&p, "1", "wps_adm_state").await, "1");
    let g = resumen(
        &p,
        &cookie,
        "wifi.red_5",
        json!({ "activa": "true", "nombre": "red-de-juego", "wps": "false" }),
    )
    .await;
    assert_eq!(cambios_del_grupo(&g).len(), 3, "{g}");
    let id = confirmar(&p, &cookie, &g, &[]).await;
    assert_eq!(esperar_final(&p, &cookie, id).await["estado"], "Aplicado");
    sin_ssid_hide(&ultima_escritura(&p));
    assert_eq!(del_punto_de_acceso(&p, "1", "ssid_hide").await, "0");
    assert_eq!(del_punto_de_acceso(&p, "1", "ssid").await, "red-de-juego");
    assert_eq!(del_punto_de_acceso(&p, "1", "wps_adm_state").await, "0");
}

/// «Mostrar el nombre» de una red oculta: con `ssid_hide=0` el router la
/// dejaba oculta y el cambio fallaba al comprobarlo.
#[tokio::test]
async fn mostrar_una_red_oculta() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    p.state
        .hgu
        .write(
            "wifi.asp",
            AP,
            &[
                ("dpm_cfg_wifi_acc_pt_id", "1"),
                ("ssid_hide", "on"),
                ("wps_adm_state", "0"),
            ],
        )
        .await
        .unwrap();
    p.state.lecturas.invalidar();
    assert_eq!(del_punto_de_acceso(&p, "1", "ssid_hide").await, "1");
    let g = resumen(&p, &cookie, "wifi.red_5", json!({ "visible": "true" })).await;
    let id = confirmar(&p, &cookie, &g, &[]).await;
    let c = esperar_final(&p, &cookie, id).await;
    assert_eq!(c["estado"], "Aplicado", "{c}");
    sin_ssid_hide(&ultima_escritura(&p));
    assert_eq!(del_punto_de_acceso(&p, "1", "ssid_hide").await, "0");
}

/// Ocultar la red (sin WPS) manda la casilla marcada, como la web.
#[tokio::test]
async fn ocultar_manda_la_casilla_marcada() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let g = resumen(
        &p,
        &cookie,
        "wifi.red_5",
        json!({ "visible": "false", "wps": "false" }),
    )
    .await;
    let id = confirmar(&p, &cookie, &g, &[]).await;
    assert_eq!(esperar_final(&p, &cookie, id).await["estado"], "Aplicado");
    let ps = ultima_escritura(&p);
    assert!(
        ps.iter().any(|(k, v)| k == "ssid_hide" && v == "on"),
        "{ps:?}"
    );
    assert_eq!(del_punto_de_acceso(&p, "1", "ssid_hide").await, "1");
}
