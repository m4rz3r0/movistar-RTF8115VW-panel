//! Modos de visualización (texto, gráfica, mixto): preferencia por usuario,
//! `<html data-vista>` y lo que pinta la página de estado en cada modo.

use crate::comun::{
    Panel, PanelPrueba, arrancar_sondeo, body_text, esperar_hasta, get_con_cookie, llamar,
    login_body, ok, post_form, send, sesion, set_cookie,
};
use panel::poller::PollerHandle;
use serde_json::json;
use std::time::Duration;

/// Panel con sesión y con datos del router (la página de estado pinta los
/// indicadores solo cuando hay un dato).
async fn panel_con_datos() -> (Panel, String, PollerHandle) {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let h = arrancar_sondeo(&mut p);
    esperar_hasta(Duration::from_secs(5), "primer dato", async || h.healthy()).await;
    (p, cookie, h)
}

async fn pagina(p: &Panel, ruta: &str, cookie: &str) -> String {
    body_text(get_con_cookie(&p.app, ruta, cookie).await).await
}

async fn guardar(p: &Panel, cookie: &str, modo: &str) {
    ok(p, "save_view", json!({ "modo": modo }), cookie).await;
}

#[tokio::test]
async fn vista_por_usuario() {
    let (p, cookie, _h) = panel_con_datos().await;
    panel::auth::create_user(&p.state.db, "otra", "otra contraseña larga")
        .await
        .unwrap();
    let resp = send(
        &p.app,
        post_form(
            "/api/login",
            &login_body("otra", "otra contraseña larga"),
            "127.0.0.1",
        ),
    )
    .await;
    assert_eq!(resp.status(), 200);
    let otra = set_cookie(&resp)
        .split(';')
        .next()
        .unwrap()
        .trim()
        .to_owned();

    guardar(&p, &cookie, "texto").await;
    guardar(&p, &otra, "grafica").await;
    let html = pagina(&p, "/", &cookie).await;
    assert!(html.contains(r#"data-vista="texto""#), "{html}");
    let html = pagina(&p, "/", &otra).await;
    assert!(html.contains(r#"data-vista="grafica""#), "{html}");
    // Se conserva en otras páginas y en una sesión nueva.
    let html = pagina(&p, "/panel", &cookie).await;
    assert!(html.contains(r#"data-vista="texto""#), "{html}");
    let nueva = crate::comun::sesion_de(&p).await;
    let html = pagina(&p, "/", &nueva).await;
    assert!(html.contains(r#"data-vista="texto""#), "{html}");
    // Volver a «mixto» lo deja como al principio.
    guardar(&p, &cookie, "mixto").await;
    let html = pagina(&p, "/", &cookie).await;
    assert!(html.contains(r#"data-vista="mixto""#), "{html}");
}

#[tokio::test]
async fn guardar_vista_exige_sesion() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let (status, body) = llamar(&p, "save_view", json!({ "modo": "texto" }), None).await;
    assert_eq!(status, 401, "{body}");
    // Un modo que no existe no se guarda.
    let cookie = sesion(&p).await;
    let (status, body) = llamar(&p, "save_view", json!({ "modo": "otro" }), Some(&cookie)).await;
    assert_ne!(status, 200, "{body}");
    let html = pagina(&p, "/", &cookie).await;
    assert!(html.contains(r#"data-vista="mixto""#), "{html}");
}
