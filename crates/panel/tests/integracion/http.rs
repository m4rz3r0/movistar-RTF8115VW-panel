//! Pruebas HTTP del panel en proceso, contra `router-sim`.

use crate::comun::{
    ORIGIN, PANEL_PASS, PANEL_USER, Panel, PanelPrueba, body_text, con_usuario, esperar_hasta, get,
    get_con_cookie, login_body, post_form, send, sesion,
};
use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{Request, Response, StatusCode},
};
use panel::poller::{Poller, PollerConfig};
use std::{net::SocketAddr, time::Duration};

const CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'";

async fn json(resp: Response<Body>) -> serde_json::Value {
    let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

/// Arranca el sondeo con intervalos cortos y un cliente del router de tiempo
/// de espera corto, y espera a que `/salud` lo vea sano.
async fn con_sondeo(p: &mut Panel) {
    let mut cfg = hgu::ClientConfig::new(&p.sim.base_url, crate::comun::USER, crate::comun::PASS);
    cfg.timeout = Duration::from_millis(500);
    cfg.min_gap = Duration::from_millis(1);
    p.state.hgu = hgu::Client::new(cfg);
    p.app = panel::build_router(p.state.clone());
    let h = Poller::spawn_with(
        p.state.clone(),
        PollerConfig {
            fast: Duration::from_millis(100),
            ..PollerConfig::default()
        },
    );
    esperar_hasta(Duration::from_secs(5), "sondeo sin datos", async || {
        h.healthy()
    })
    .await;
}

/// Un cliente del router nuevo (sin ninguna comunicación aún) en el panel.
fn cliente_nuevo(p: &mut Panel) {
    let mut cfg = hgu::ClientConfig::new(&p.sim.base_url, crate::comun::USER, crate::comun::PASS);
    cfg.timeout = Duration::from_millis(500);
    cfg.min_gap = Duration::from_millis(1);
    p.state.hgu = hgu::Client::new(cfg);
    p.app = panel::build_router(p.state.clone());
}

/// Sin datos del sondeo, `/health` dice cómo acabó la última comunicación
/// real con el router: «pendiente» si aún no hubo ninguna (justo al
/// arrancar) y «ok» si el panel ya lo leyó (justo después de desplegar, las
/// lecturas de las páginas iban bien y decía «error»).
#[tokio::test]
async fn salud_sin_sondeo_dice_la_ultima_comunicacion() {
    for (leer, router) in [(false, "pendiente"), (true, "ok")] {
        let mut p = PanelPrueba::nuevo().arrancar().await;
        cliente_nuevo(&mut p);
        if leer {
            p.state.hgu.call("cbGetSummary", &[]).await.unwrap();
        }
        let body = json(get(&p.app, "/health").await).await;
        assert_eq!(body["ok"], true, "{body}");
        assert_eq!(body["router"], router, "{body}");
    }
}

/// Con el sondeo en marcha, `/health` y `/salud` (el que pide quien instala
/// las versiones) responden lo mismo. Si el router deja de responder, siguen
/// respondiendo enseguida con «error».
#[tokio::test]
async fn salud_responde_con_los_dos_nombres() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    con_sondeo(&mut p).await;
    for ruta in ["/health", "/salud"] {
        let resp = get(&p.app, ruta).await;
        assert_eq!(resp.status(), StatusCode::OK, "{ruta}");
        assert_eq!(
            json(resp).await,
            serde_json::json!({"ok": true, "router": "ok"}),
            "{ruta}"
        );
    }
    p.sim.control.set_unresponsive(true);
    // En cuanto una petición del sondeo agota su tiempo de espera (500 ms).
    esperar_hasta(
        Duration::from_secs(5),
        "sin el error del router",
        async || {
            p.state.hgu.contacto().map(|c| c.estado)
                == Some(hgu::client::EstadoContacto::SinRespuesta)
        },
    )
    .await;
    for ruta in ["/health", "/salud"] {
        let start = std::time::Instant::now();
        let resp = get(&p.app, ruta).await;
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "{ruta}: {:?}",
            start.elapsed()
        );
        assert_eq!(resp.status(), StatusCode::OK, "{ruta}");
        assert_eq!(
            json(resp).await,
            serde_json::json!({"ok": true, "router": "error"}),
            "{ruta}"
        );
    }
}

/// La versión solo la oye quien pregunta desde el propio equipo.
#[tokio::test]
async fn salud_dice_la_version_solo_en_local() {
    let p = PanelPrueba::nuevo().arrancar().await;
    for (de, version) in [
        ("127.0.0.1", Some(env!("CARGO_PKG_VERSION"))),
        ("192.0.2.77", None),
    ] {
        let mut req = Request::get("/salud").body(Body::empty()).unwrap();
        let de: SocketAddr = format!("{de}:50000").parse().unwrap();
        req.extensions_mut().insert(ConnectInfo(de));
        let body = json(send(&p.app, req).await).await;
        assert_eq!(body["ok"], true, "{body}");
        assert_eq!(body["version"].as_str(), version, "{de}: {body}");
    }
}

fn assert_cabeceras_fijas(resp: &Response<Body>, uri: &str) {
    let h = resp.headers();
    assert_eq!(h["referrer-policy"], "same-origin", "{uri}");
    assert_eq!(h["x-content-type-options"], "nosniff", "{uri}");
    assert_eq!(h["x-frame-options"], "DENY", "{uri}");
    assert_eq!(h["strict-transport-security"], "max-age=31536000", "{uri}");
}

#[tokio::test]
async fn cabeceras_de_seguridad_presentes() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let resp = get(&p.app, "/health").await;
    assert_eq!(resp.headers()["content-security-policy"], CSP);
    assert_cabeceras_fijas(&resp, "/health");
}

/// Comprueba que una página HTML de Leptos lleva la CSP global con el nonce
/// de sus scripts en línea añadido a `script-src`.
async fn assert_csp_con_nonce(resp: Response<Body>, uri: &str) {
    assert_cabeceras_fijas(&resp, uri);
    let csp = resp.headers()["content-security-policy"]
        .to_str()
        .unwrap()
        .to_owned();
    let html = body_text(resp).await;
    let nonce = html
        .split("nonce=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("la página lleva scripts con nonce");
    assert!(!nonce.is_empty(), "{uri}");
    let esperada = CSP.replace(
        "script-src 'self' 'wasm-unsafe-eval'",
        &format!("script-src 'self' 'wasm-unsafe-eval' 'nonce-{nonce}'"),
    );
    assert_eq!(csp, esperada, "{uri}");
}

#[tokio::test]
async fn pagina_leptos_lleva_csp_con_su_nonce() {
    let p = PanelPrueba::nuevo().arrancar().await;
    crate::comun::con_usuario(&p).await;
    let resp = get(&p.app, "/login").await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_csp_con_nonce(resp, "/login").await;
}

/// La 404 la genera Leptos (página HTML con sus scripts): también lleva nonce.
#[tokio::test]
async fn pagina_no_encontrada_lleva_csp_con_su_nonce() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let resp = get(&p.app, "/no-existe").await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    assert_csp_con_nonce(resp, "/no-existe").await;
}

#[tokio::test]
async fn fichero_estatico_con_cabeceras() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let resp = get(&p.app, "/pkg/panel.css").await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.headers()["content-security-policy"], CSP);
    assert_cabeceras_fijas(&resp, "/pkg/panel.css");
    assert_eq!(body_text(resp).await, "main { padding: 0 }\n");
}

#[tokio::test]
async fn portada_renderiza_en_servidor() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let resp = get_con_cookie(&p.app, "/", &cookie).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let html = body_text(resp).await;
    // Sin haber leído aún el router, la marca no nombra ningún modelo.
    assert!(html.contains("<title>Router</title>"), "{html}");
    assert!(!html.contains("data-modelo"), "{html}");
}

/// La marca (título, cabecera y `<html data-modelo>`, que el navegador lee
/// al hidratar) es el modelo que el panel ha leído del router, no uno fijo.
#[tokio::test]
async fn la_marca_es_el_modelo_leido_del_router() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    for modelo in ["RTF8115VW", "RTF8316VW"] {
        p.state.catalogo.fijar_modelo(modelo);
        let html = body_text(get_con_cookie(&p.app, "/", &cookie).await).await;
        assert!(
            html.contains(&format!("<title>Router · {modelo}</title>")),
            "{html}"
        );
        assert!(
            html.contains(&format!("data-modelo=\"{modelo}\"")),
            "{html}"
        );
        assert!(
            html.contains(&format!("<span class=\"marca-nombre\">{modelo}</span>")),
            "{html}"
        );
        let login = body_text(get(&p.app, "/login").await).await;
        assert!(
            login.contains(&format!("<p class=\"acceso-marca\">{modelo}</p>")),
            "{login}"
        );
    }
    // Un nombre que no parece un modelo (lo da el router) no se enseña.
    p.state.catalogo.fijar_modelo("<script>x</script>");
    let html = body_text(get_con_cookie(&p.app, "/", &cookie).await).await;
    assert!(html.contains("<title>Router</title>"), "{html}");
    assert!(!html.contains("<script>x"), "{html}");
}

/// Con varios orígenes en `RP_ORIGIN`, cualquiera de ellos vale en `Origin`;
/// uno ajeno, no.
#[tokio::test]
async fn segundo_origen_aceptado_y_ajeno_rechazado() {
    const SEGUNDO: &str = "https://panel.example";
    let p = PanelPrueba::nuevo()
        .config(|c| c.public_origins = vec![ORIGIN.into(), SEGUNDO.into()])
        .arrancar()
        .await;
    con_usuario(&p).await;
    // Sin `Sec-Fetch-Site`, manda `Origin`.
    let desde = |origen: &'static str| {
        let mut req = post_form(
            "/api/login",
            &login_body(PANEL_USER, PANEL_PASS),
            "127.0.0.1",
        );
        req.headers_mut().remove("sec-fetch-site");
        req.headers_mut().insert("origin", origen.parse().unwrap());
        req
    };
    assert_eq!(send(&p.app, desde(ORIGIN)).await.status(), StatusCode::OK);
    assert_eq!(send(&p.app, desde(SEGUNDO)).await.status(), StatusCode::OK);
    let resp = send(&p.app, desde("https://otro.example")).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    assert!(resp.headers().get("set-cookie").is_none());
}

/// Las direcciones de antes (en castellano) llevan a las nuevas con un 308
/// y su consulta, antes de pedir sesión: los marcadores siguen valiendo.
#[tokio::test]
async fn las_direcciones_de_antes_llevan_a_las_nuevas() {
    let p = PanelPrueba::nuevo().arrancar().await;
    for (antes, despues) in [
        ("/historial", "/history"),
        ("/historial?pagina=2", "/history?pagina=2"),
        ("/instalar", "/setup"),
        ("/ajustes/wifi/red-5", "/settings/wifi/network-5"),
        ("/ajustes/red_local", "/settings/local-network"),
        ("/explorador/cortafuegos", "/explorer/firewall"),
        ("/router/conexion", "/router/connection"),
        ("/recomendaciones/preferencias", "/"),
    ] {
        let resp = get(&p.app, antes).await;
        assert_eq!(resp.status(), 308, "{antes}");
        assert_eq!(resp.headers()["location"], despues, "{antes}");
    }
    // Lo que no es una dirección de antes sigue su camino.
    assert_ne!(get(&p.app, "/history").await.status(), 308);
    assert_eq!(get(&p.app, "/ajustes/no-existe").await.status(), 404);
}

/// Toda respuesta de `/api/` va con `no-store`, aunque su función no lo
/// pida (y también un error).
#[tokio::test]
async fn las_server_functions_no_se_guardan_en_cache() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = crate::comun::sesion(&p).await;
    for (f, cookie) in [
        ("whoami", Some(cookie.as_str())),
        ("get_panel_settings", None),
    ] {
        let mut req = crate::comun::post_json(&format!("/api/{f}"), "{}", "127.0.0.1");
        if let Some(c) = cookie {
            req.headers_mut().insert("cookie", c.parse().unwrap());
        }
        let resp = crate::comun::send(&p.app, req).await;
        assert_eq!(
            resp.headers()["cache-control"],
            "no-store",
            "{f}: {}",
            resp.status()
        );
    }
}
