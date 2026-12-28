//! «Registro del router» (Ajustes → Sistema): exporta el registro del
//! sistema como syslog.asp (`cbSetSyslog` con solo `export=EXPORT`) y lo
//! lee de `/syslog.log`, sin pasar por el gestor ni cambiar ningún ajuste.

use crate::comun::{PanelPrueba, llamar, ok, sesion};
use serde_json::json;

const LEER: &str = "get_router_log";

#[tokio::test]
async fn exige_sesion() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let (status, _) = llamar(&p, LEER, json!({}), None).await;
    assert_eq!(status, 401);
    assert!(p.sim.control.writes().is_empty());
}

#[tokio::test]
async fn exporta_y_devuelve_el_registro_sin_cambiar_nada() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let antes = p.state.hgu.call("cbGetSyslog", &[]).await.unwrap();
    let r = ok(&p, LEER, json!({}), &cookie).await;
    assert!(
        r["texto"].as_str().unwrap().contains("syslogd started"),
        "{r}"
    );
    assert_eq!(r["recortado"], false);
    // Solo la exportación, con el sessionKey válido (el simulador no anota
    // las escrituras sin él) y nada más.
    assert_eq!(
        p.sim.control.writes(),
        vec![(
            "cbSetSyslog".to_owned(),
            vec![("export".to_owned(), "EXPORT".to_owned())]
        )]
    );
    assert_eq!(p.state.hgu.call("cbGetSyslog", &[]).await.unwrap(), antes);
}

/// Con el registro apagado en el router (`syslog_enable=0`) no hay nada que
/// leer: se dice, para que no parezca un registro vacío sin más.
#[tokio::test]
async fn con_el_registro_apagado_lo_dice() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let r = ok(&p, LEER, json!({}), &cookie).await;
    assert_eq!(r["apagado"], false, "{r}");
    p.state
        .hgu
        .write("syslog.asp", "cbSetSyslog", &[("syslog_enable", "0")])
        .await
        .unwrap();
    p.sim.control.fijar_registro("");
    let r = ok(&p, LEER, json!({}), &cookie).await;
    assert_eq!(r["apagado"], true, "{r}");
    assert_eq!(r["texto"], "", "{r}");
}
