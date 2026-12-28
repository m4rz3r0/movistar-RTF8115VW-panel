//! Mejoras con lecturas que fallan: lo que no se lee no cuenta como hecho.

use super::{dns_del_pool, escribir, grupo, lote, mejoras, paso, pendientes, preparar};
use crate::comun::PanelPrueba;
use serde_json::json;

/// Vigilancia 1: la red de invitados no se puede leer.
#[tokio::test]
async fn lote_con_invitados_sin_leer() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    p.sim
        .control
        .fail_reads_con("cbGetWifiAccPt", "dpm_cfg_wifi_acc_pt_id", "2", true);
    let m = mejoras(&p, &cookie).await;
    for clave in ["wps@invitados", "wpa2@invitados", "aislar_invitados"] {
        let e = &paso(&m, "seguridad", clave)["estado"];
        assert!(e["SinLeer"]["motivo"].is_string(), "{clave}: {e}");
    }
    assert_eq!(paso(&m, "seguridad", "wps@red-5")["estado"], "Pendiente");
    assert_eq!(m["pendientes"], 5, "{m}");
    // Los tres pasos de invitados no cuentan: de 12 pasos quedan 9, y de
    // los 5 pendientes con las fixtures sale el WPS de invitados: 4 de 9 (el
    // contador, 5, suma el DNS de Privacidad).
    assert_eq!(lote(&m, "seguridad")["estado"], pendientes(4, 9), "{m}");
    let g = grupo(&p, &cookie, "seguridad", json!({})).await;
    for paso in g["pasos"].as_array().unwrap() {
        assert!(
            !paso["titulo"]
                .as_str()
                .unwrap()
                .starts_with("ajuste-wifi-invitados"),
            "{paso}"
        );
    }
    assert!(g["aviso"].is_string(), "{g}");
    assert!(g["aviso"].as_str().unwrap().contains('3'), "{g}");
}

/// Con la gestión remota sin leer y lo demás de Privacidad hecho, el lote
/// no sale «aplicado» ni la revisión dice «ya aplicado».
#[tokio::test]
async fn sin_leer_y_lo_demas_hecho_no_es_aplicado() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    dns_del_pool(&p, "9.9.9.9", "149.112.112.112").await;
    escribir(
        &p,
        "ntp.asp",
        "cbSetTimeNtp",
        &[("ntp_svr_1", "hora.roa.es")],
    )
    .await;
    p.sim.control.fail_reads("cbGetTr69Config", true);
    let m = mejoras(&p, &cookie).await;
    let motivo = lote(&m, "privacidad")["estado"]["SinLeer"]["motivo"]
        .as_str()
        .unwrap_or_else(|| panic!("{m}"))
        .to_owned();
    assert!(motivo.contains('2'), "{motivo}");
    let (status, body) = preparar(&p, &cookie, "privacidad", json!({})).await;
    assert_eq!(status, 409, "{body}");
    assert!(!body.contains("ya está aplicado"), "{body}");
    assert!(body.contains("leer"), "{body}");
}
