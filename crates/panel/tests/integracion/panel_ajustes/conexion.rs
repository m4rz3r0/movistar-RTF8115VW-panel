//! Conexión con el router: credenciales, reautenticación y firmware sin probar.

use super::*;

#[tokio::test]
async fn credenciales_no_se_cambian_con_cambio_activo() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    reautenticar(&p, &cookie).await;
    let antes = credenciales(&p).await;
    // Un cambio que se queda a medias: el router deja de responder tras la
    // escritura.
    let prep = ok(
        &p,
        "prepare_change",
        json!({ "peticion": { "funcion": "cbSetUpnpCfg", "instancia": null,
            "valores": [["adm_state", "1"]], "borrar": false } }),
        &cookie,
    )
    .await;
    p.sim.control.hang_after_next_write();
    let cambio = {
        let app = p.app.clone();
        let mut req = post_json(
            "/api/confirm_change",
            &json!({ "token": prep["token"], "palabra": null }).to_string(),
            "127.0.0.1",
        );
        req.headers_mut().insert("cookie", cookie.parse().unwrap());
        tokio::spawn(async move { send(&app, req).await.status() })
    };
    let gestor = p.state.cambios().unwrap();
    esperar_hasta(Duration::from_secs(5), "sin cambio activo", async || {
        gestor.activo().is_some() && !p.sim.control.writes().is_empty()
    })
    .await;
    p.sim.control.set_password(NUEVA);
    let (status, body) = llamar(
        &p,
        "save_router_connection",
        router(&p, NUEVA),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains(&es("panel-error-cambio-en-curso")), "{body}");
    assert_eq!(credenciales(&p).await, antes, "la base de datos no cambia");

    // Al terminar el cambio, ya se puede.
    p.sim.control.set_password(PASS);
    p.sim.control.set_unresponsive(false);
    let _ = cambio.await;
    esperar_hasta(Duration::from_secs(10), "el cambio no acaba", async || {
        gestor.activo().is_none()
    })
    .await;
}

#[tokio::test]
async fn guardar_router_exige_reautenticacion() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    p.sim.control.set_password(NUEVA);
    let (status, body) = llamar(
        &p,
        "save_router_connection",
        router(&p, NUEVA),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 401, "{body}");
    assert!(body.contains(panel::auth::ERROR_REAUTENTICACION), "{body}");
    assert_eq!(credenciales(&p).await.contrasena, PASS);

    // Contraseña del panel mala: 403 y no abre la ventana.
    let (status, _) = llamar(
        &p,
        "reauthenticate",
        json!({ "contrasena": "no es la buena" }),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 403);
    // Sin sesión, ni reautenticar.
    let (status, _) = llamar(
        &p,
        "reauthenticate",
        json!({ "contrasena": PANEL_PASS }),
        None,
    )
    .await;
    assert_eq!(status, 401);

    // Espera del freno tras el fallo de antes.
    sqlx::query("UPDATE login_attempts SET last_failure_ms = last_failure_ms - 60000")
        .execute(&p.state.db)
        .await
        .unwrap();
    reautenticar(&p, &cookie).await;
    let r = ok(&p, "save_router_connection", router(&p, NUEVA), &cookie).await;
    assert_eq!(r["modelo"], "RTF8115VW", "{r}");
    assert_eq!(credenciales(&p).await.contrasena, NUEVA);
    // El cliente del panel entra ya con la nueva: la vieja no vale.
    p.sim.control.invalidate_sessions();
    hgu::read::summary(&p.state.hgu).await.unwrap();
}

#[tokio::test]
async fn reautenticacion_dura_5_minutos() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    reautenticar(&p, &cookie).await;
    let hasta: i64 = sqlx::query_scalar("SELECT reautenticado_hasta FROM sessions")
        .fetch_one(&p.state.db)
        .await
        .unwrap();
    let ahora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    assert!((ahora + 295..=ahora + 301).contains(&hasta), "{hasta}");
    ok(&p, "confirm_firmware", json!({}), &cookie).await;
    // Pasada la ventana, otra vez 401.
    sqlx::query("UPDATE sessions SET reautenticado_hasta = reautenticado_hasta - 301")
        .execute(&p.state.db)
        .await
        .unwrap();
    let (status, body) = llamar(&p, "confirm_firmware", json!({}), Some(&cookie)).await;
    assert_eq!(status, 401, "{body}");
    assert!(body.contains(panel::auth::ERROR_REAUTENTICACION), "{body}");
}

#[tokio::test]
async fn guardar_router_prueba_antes_de_guardar() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    reautenticar(&p, &cookie).await;
    let (status, body) = llamar(
        &p,
        "save_router_connection",
        router(&p, "contrasena-mala"),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 502, "{body}");
    assert_eq!(credenciales(&p).await.contrasena, PASS);
    // La prueba sola no guarda nada.
    let r = ok(&p, "test_router_connection", router(&p, PASS), &cookie).await;
    assert_eq!(r["probado"], true, "{r}");
    let (status, _) = llamar(&p, "test_router_connection", router(&p, PASS), None).await;
    assert_eq!(status, 401);
}

#[tokio::test]
async fn confirmar_firmware_quita_solo_lectura() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    instancia::escribir(&p.state.db, claves::SOLO_LECTURA, &json!(true))
        .await
        .unwrap();
    let (status, _) = llamar(&p, "confirm_firmware", json!({}), Some(&cookie)).await;
    assert_eq!(status, 401);
    assert!(instancia::solo_lectura(&p.state.db).await);
    reautenticar(&p, &cookie).await;
    ok(&p, "confirm_firmware", json!({}), &cookie).await;
    assert!(!instancia::solo_lectura(&p.state.db).await);
    assert_eq!(
        instancia::leer(&p.state.db, claves::FIRMWARE_CONFIRMADO).await,
        Some(json!(instancia::ROUTERS_PROBADOS[0]))
    );
    assert_eq!(
        ok(&p, "get_panel_settings", json!({}), &cookie).await["solo_lectura"],
        false
    );
}

async fn esperar_solo_lectura(p: &Panel, valor: bool) {
    esperar_hasta(
        Duration::from_secs(5),
        &format!("solo lectura no pasa a {valor}"),
        async || instancia::solo_lectura(&p.state.db).await == valor,
    )
    .await;
}

const SIN_PROBAR_A: &str = "ES_g99.00_RTF_TEF001_V99.00_V001";

const SIN_PROBAR_B: &str = "ES_g99.01_RTF_TEF001_V99.01_V001";

#[tokio::test]
async fn firmware_confirmado_solo_vale_para_esa_version() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    p.sim.control.set_firmware(SIN_PROBAR_A);
    sondeo_rapido(&mut p);
    let cookie = sesion(&p).await;
    // El sondeo aplica la regla al leer el firmware.
    esperar_solo_lectura(&p, true).await;
    reautenticar(&p, &cookie).await;
    ok(&p, "confirm_firmware", json!({}), &cookie).await;
    assert!(!instancia::solo_lectura(&p.state.db).await);
    assert_eq!(
        instancia::leer(&p.state.db, claves::FIRMWARE_CONFIRMADO).await,
        Some(json!(["RTF8115VW", SIN_PROBAR_A]))
    );
    // Una actualización a otro firmware sin probar vuelve a solo lectura.
    p.sim.control.set_firmware(SIN_PROBAR_B);
    esperar_solo_lectura(&p, true).await;
    // Y uno probado la quita.
    p.sim
        .control
        .set_firmware(panel::instancia::ROUTERS_PROBADOS[0].1);
    esperar_solo_lectura(&p, false).await;
}

/// Cambiar el router por otro modelo lleva el panel a solo lectura en el
/// siguiente sondeo, aunque tenga un firmware probado, y confirmar el
/// firmware no lo saca: avisa del modelo.
#[tokio::test]
async fn otro_modelo_queda_en_solo_lectura_y_no_se_confirma() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    sondeo_rapido(&mut p);
    let cookie = sesion(&p).await;
    esperar_solo_lectura(&p, false).await;
    p.sim.control.set_modelo("RTF9999VW");
    esperar_solo_lectura(&p, true).await;
    // El catálogo sabe el modelo: decide qué funciones se escriben en él.
    assert_eq!(p.state.catalogo.modelo(), "RTF9999VW");
    reautenticar(&p, &cookie).await;
    let (status, body) = llamar(&p, "confirm_firmware", json!({}), Some(&cookie)).await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("RTF9999VW"), "{body}");
    assert!(instancia::solo_lectura(&p.state.db).await);
    assert_eq!(
        instancia::leer(&p.state.db, claves::FIRMWARE_CONFIRMADO).await,
        None
    );
    // De vuelta al modelo probado, se escribe otra vez.
    p.sim.control.set_modelo(instancia::ROUTERS_PROBADOS[0].0);
    esperar_solo_lectura(&p, false).await;
    assert_eq!(p.state.catalogo.modelo(), instancia::ROUTERS_PROBADOS[0].0);
}

/// La conexión con el router vive en «Configuración del router → Conexión
/// con el router» (`/router/connection`), no en «Ajustes del panel»; `/router`
/// lleva allí.
#[tokio::test]
async fn conexion_con_el_router_en_su_seccion() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let resp = get_con_cookie(&p.app, "/router/connection", &cookie).await;
    assert_eq!(resp.status(), 200);
    let html = body_text(resp).await;
    assert!(html.contains(&es("router-conexion")), "{html}");
    assert!(html.contains(r#"id="panel-router-url""#), "{html}");
    // La red detectada, en la misma página.
    assert!(html.contains(&es("router-red-titulo")), "{html}");
    let internet = es_con(
        "router-red-internet-tipo",
        &[("conexion", "ip2".into()), ("tipo", "PPPoE".into())],
    );
    assert!(html.contains(&internet), "{html}");
    assert!(html.contains(r#"id="router-red-conexion""#), "{html}");
    assert!(!html.contains(PASS));
    assert!(html.contains(r#"id="panel-router-contrasena""#));
    // Ninguna otra página la lleva: ni el Estado ni Ajustes.
    for ruta in [
        "/",
        "/settings/internet",
        "/settings/wifi",
        "/settings/local-network",
        "/settings/ports",
        "/settings/security",
        "/settings/phone",
        "/settings/system",
    ] {
        let resp = get_con_cookie(&p.app, ruta, &cookie).await;
        assert_eq!(resp.status(), 200, "{ruta}");
        assert!(!body_text(resp).await.contains(PASS), "{ruta}");
    }

    // Como la pide el navegador.
    let resp = send(
        &p.app,
        axum::http::Request::get("/router")
            .header("cookie", &cookie)
            .header("accept", "text/html")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert!(resp.status().is_redirection(), "{}", resp.status());
    assert_eq!(resp.headers()["location"], "/router/connection");
}

/// RTF8316VW con su firmware: el panel deja de estar en solo lectura, pero
/// solo escribe lo comprobado en ese modelo; lo demás (IPv6) responde
/// «sin comprobar» sin mandar nada al router.
#[tokio::test]
async fn rtf8316vw_solo_escribe_lo_comprobado_en_el() {
    let (p, cookie) = PanelPrueba::nuevo()
        .config(|c| c.habilitar_todo = false)
        .arrancar_con_gestor()
        .await;
    p.sim.control.set_modelo("RTF8316VW");
    p.sim.control.set_firmware("GL_g1.18_R8316_V2.19");
    let probado = instancia::fijar_modo_firmware(
        &p.state.db,
        &p.state.catalogo,
        "RTF8316VW",
        "GL_g1.18_R8316_V2.19",
    )
    .await
    .unwrap();
    assert!(probado);
    assert!(!instancia::solo_lectura(&p.state.db).await);
    let peticion = |funcion: &str, param: &str| {
        json!({ "peticion": { "funcion": funcion, "instancia": null,
            "valores": [[param, "1"]], "borrar": false } })
    };
    let (status, body) = llamar(
        &p,
        "prepare_change",
        peticion("cbSetNatConfig", "sip_enable"),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = llamar(
        &p,
        "prepare_change",
        peticion("cbSetLanIPv6Config", "ipv6_adm_state"),
        Some(&cookie),
    )
    .await;
    assert_ne!(status, 200, "{body}");
    assert!(body.contains(&es("funcion-sin-comprobar")), "{body}");
    assert!(p.sim.control.writes().is_empty());
}

/// Con el inicio de sesión del router bloqueado (como el RTF8316VW tras
/// varios intentos fallidos), guardar las credenciales falla y no cambia
/// nada; guardarlas sin comprobar sí las guarda (y pide reautenticación), el
/// panel las usa y, en cuanto el router deja entrar, lo lee con ellas.
#[tokio::test]
async fn guardar_sin_comprobar_con_el_router_bloqueado() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    p.sim.control.set_password(NUEVA);
    p.sim.control.bloquear_inicios(true);
    let (status, body) = llamar(
        &p,
        "save_router_connection_unchecked",
        router(&p, NUEVA),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 401, "sin reautenticar: {body}");
    reautenticar(&p, &cookie).await;
    let (status, body) = llamar(
        &p,
        "save_router_connection",
        router(&p, NUEVA),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 502, "{body}");
    assert!(body.contains("bloqueado"), "{body}");
    // En inglés, todo el mensaje en inglés (el 15-12 salía «Cannot sign in
    // to the router: autenticación rechazada: el router tiene bloqueado…»).
    let en = format!("{cookie}; rp_lang=en");
    let (status, body) = llamar(&p, "save_router_connection", router(&p, NUEVA), Some(&en)).await;
    assert_eq!(status, 502, "{body}");
    assert!(
        body.contains("Cannot sign in to the router: the router has locked sign-in"),
        "{body}"
    );
    assert!(
        !body.contains("bloqueado") && !body.contains("autenticación"),
        "{body}"
    );
    assert_eq!(credenciales(&p).await.contrasena, PASS);

    ok(
        &p,
        "save_router_connection_unchecked",
        router(&p, NUEVA),
        &cookie,
    )
    .await;
    assert_eq!(credenciales(&p).await.contrasena, NUEVA);
    // El router vuelve a dejar entrar: el panel entra con las guardadas.
    p.sim.control.bloquear_inicios(false);
    let s = hgu::read::summary(&p.state.hgu).await.unwrap();
    assert!(!s.model.is_empty());
    // Campos vacíos o una dirección que no vale: 400 y nada cambia.
    let (status, _) = llamar(
        &p,
        "save_router_connection_unchecked",
        json!({ "url": "no es una url", "usuario": USER, "contrasena": "x" }),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(credenciales(&p).await.contrasena, NUEVA);
}

#[tokio::test]
async fn la_confirmacion_y_las_pruebas_son_por_modelo() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    for (modelo, firmware) in instancia::ROUTERS_PROBADOS {
        assert!(instancia::router_probado(modelo, firmware));
        for (otro, _) in instancia::ROUTERS_PROBADOS {
            if otro != modelo {
                assert!(!instancia::router_probado(otro, firmware));
            }
        }
    }
    p.sim.control.set_firmware(SIN_PROBAR_A);
    reautenticar(&p, &cookie).await;
    ok(&p, "confirm_firmware", json!({}), &cookie).await;
    instancia::fijar_modo_firmware(&p.state.db, &p.state.catalogo, "RTF8316VW", SIN_PROBAR_A)
        .await
        .unwrap();
    assert!(instancia::solo_lectura(&p.state.db).await);
}
