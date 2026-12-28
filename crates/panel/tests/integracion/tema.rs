//! Tema de la interfaz (automático, oscuro, claro): preferencia por usuario
//! y `<html data-tema>` pintado por el servidor, sin esperar a JavaScript.

use crate::comun::{Panel, PanelPrueba, body_text, get_con_cookie, llamar, ok, sesion};
use serde_json::json;

/// El tema con el que llega pintada la portada.
async fn tema(p: &Panel, cookie: &str) -> String {
    let html = body_text(get_con_cookie(&p.app, "/", cookie).await).await;
    let (_, resto) = html.split_once(r#"data-tema=""#).expect("sin data-tema");
    resto.split('"').next().unwrap_or_default().to_owned()
}

#[tokio::test]
async fn el_tema_llega_al_html() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    // Sin elegir: automático, y el navegador decide con su preferencia.
    let html = body_text(get_con_cookie(&p.app, "/", &cookie).await).await;
    assert!(html.contains(r#"data-tema="automatico""#), "{html}");
    assert!(
        html.contains(r#"<meta name="color-scheme" content="dark light""#),
        "{html}"
    );
    ok(&p, "save_ui_theme", json!({ "tema": "claro" }), &cookie).await;
    for ruta in ["/", "/panel", "/settings/wifi"] {
        let html = body_text(get_con_cookie(&p.app, ruta, &cookie).await).await;
        assert!(html.contains(r#"data-tema="claro""#), "{ruta}: {html}");
    }
    // La pantalla de entrada, sin sesión: automático.
    let html = body_text(get_con_cookie(&p.app, "/login", "").await).await;
    assert!(html.contains(r#"data-tema="automatico""#), "{html}");
}

#[tokio::test]
async fn preferencia_de_tema_se_guarda() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    assert_eq!(tema(&p, &cookie).await, "automatico");
    ok(&p, "save_ui_theme", json!({ "tema": "oscuro" }), &cookie).await;
    assert_eq!(tema(&p, &cookie).await, "oscuro");
    // Se conserva en una sesión nueva del mismo usuario.
    let nueva = crate::comun::sesion_de(&p).await;
    assert_eq!(tema(&p, &nueva).await, "oscuro");
    // Un tema que no existe no se guarda.
    let (status, body) = llamar(
        &p,
        "save_ui_theme",
        json!({ "tema": "rosa" }),
        Some(&cookie),
    )
    .await;
    assert_ne!(status, 200, "{body}");
    assert_eq!(tema(&p, &cookie).await, "oscuro");
    // Volver a automático lo deja como al principio.
    ok(
        &p,
        "save_ui_theme",
        json!({ "tema": "automatico" }),
        &cookie,
    )
    .await;
    assert_eq!(tema(&p, &cookie).await, "automatico");
}

#[tokio::test]
async fn guardar_tema_exige_sesion() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let (status, body) = llamar(&p, "save_ui_theme", json!({ "tema": "claro" }), None).await;
    assert_eq!(status, 401, "{body}");
}
