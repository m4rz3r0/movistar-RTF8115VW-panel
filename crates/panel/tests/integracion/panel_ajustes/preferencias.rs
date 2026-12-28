//! Parámetros de la instancia: idioma y zona horaria.

use super::*;

#[tokio::test]
async fn cada_parametro_se_guarda_por_su_cuenta() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    ok(
        &p,
        "save_instance_settings",
        json!({ "campos": campos() }),
        &cookie,
    )
    .await;
    // Guardar solo el idioma no toca la zona.
    ok(
        &p,
        "save_instance_settings",
        json!({ "campos": { "idioma": { "Fijo": "En" } } }),
        &cookie,
    )
    .await;
    let v = ok(&p, "get_panel_settings", json!({}), &cookie).await;
    assert_eq!(v["zona_horaria"], "UTC+01:00");
    assert_eq!(v["idioma"], json!({ "Fijo": "En" }));
}

/// Zonas horarias que se aceptan (Península, Canarias, UTC y desfases fijos
/// de hasta 14 h) y que pasan a usarse en el acto; las demás, 400 sin tocar
/// nada.
#[tokio::test]
async fn zona_valida_y_no_valida() {
    use panel::ui::charts::Zona;
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    assert_eq!(p.state.zona(), Zona::Peninsular);
    for (zona, guardada, en_memoria) in [
        ("Atlantic/Canary", "Atlantic/Canary", Zona::Canarias),
        ("UTC", "UTC", Zona::Fija(0)),
        (" UTC+00:00 ", "UTC", Zona::Fija(0)),
        ("UTC-03:30", "UTC-03:30", Zona::Fija(-12_600)),
        ("UTC+14:00", "UTC+14:00", Zona::Fija(50_400)),
        ("Europe/Madrid", "Europe/Madrid", Zona::Peninsular),
        ("", "Europe/Madrid", Zona::Peninsular),
    ] {
        let c = ok(
            &p,
            "save_instance_settings",
            json!({ "campos": { "zona_horaria": zona } }),
            &cookie,
        )
        .await;
        assert_eq!(c["zona_horaria"], guardada, "{zona}");
        let v = ok(&p, "get_panel_settings", json!({}), &cookie).await;
        assert_eq!(v["zona_horaria"], guardada, "{zona}");
        assert_eq!(p.state.zona(), en_memoria, "{zona}");
    }
    ok(
        &p,
        "save_instance_settings",
        json!({ "campos": { "zona_horaria": "Atlantic/Canary" } }),
        &cookie,
    )
    .await;
    for zona in [
        "America/New_York",
        "europe/madrid",
        "UTC+15:00",
        "UTC-14:30",
        "UTC+1",
    ] {
        let (status, body) = llamar(
            &p,
            "save_instance_settings",
            json!({ "campos": { "zona_horaria": zona } }),
            Some(&cookie),
        )
        .await;
        assert_eq!(status, 400, "{zona}: {body}");
        assert_eq!(p.state.zona(), Zona::Canarias, "{zona}");
    }
    // Al arrancar, la guardada.
    let dir = p.state.cfg.db_path.parent().unwrap();
    let otro = crate::comun::estado((*p.state.cfg).clone(), dir).await;
    assert_eq!(otro.zona(), Zona::Canarias);
}

/// La zona va en `<html data-zona>` (el navegador la lee de ahí al hidratar)
/// y las fechas de la página salen en ella.
#[tokio::test]
async fn html_lleva_data_zona() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let html = body_text(get_con_cookie(&p.app, "/panel", &cookie).await).await;
    assert!(html.contains(r#"data-zona="Europe/Madrid""#), "{html}");
    ok(
        &p,
        "save_instance_settings",
        json!({ "campos": { "zona_horaria": "Atlantic/Canary" } }),
        &cookie,
    )
    .await;
    for ruta in ["/panel", "/", "/history", "/login"] {
        // /login, sin sesión: con ella lleva a la portada.
        let resp = if ruta == "/login" {
            crate::comun::get(&p.app, ruta).await
        } else {
            get_con_cookie(&p.app, ruta, &cookie).await
        };
        let html = body_text(resp).await;
        assert!(
            html.contains(r#"data-zona="Atlantic/Canary""#),
            "{ruta}: {html}"
        );
    }
    // El selector, en «Canarias».
    let html = body_text(get_con_cookie(&p.app, "/panel", &cookie).await).await;
    assert!(
        html.contains(r#"<option value="Atlantic/Canary" selected"#),
        "{html}"
    );
    // Un desfase fijo distinto de UTC va en «Otra», con su propio selector.
    ok(
        &p,
        "save_instance_settings",
        json!({ "campos": { "zona_horaria": "UTC+05:45" } }),
        &cookie,
    )
    .await;
    let html = body_text(get_con_cookie(&p.app, "/panel", &cookie).await).await;
    assert!(html.contains(r#"data-zona="UTC+05:45""#), "{html}");
    assert!(html.contains(r#"<option value="otra" selected"#), "{html}");
    assert!(html.contains(r#"id="panel-zona-otra""#), "{html}");
    assert!(
        html.contains(r#"<option value="UTC+05:45" selected"#),
        "{html}"
    );
    // Uno válido que no está en la lista, también se ve elegido.
    ok(
        &p,
        "save_instance_settings",
        json!({ "campos": { "zona_horaria": "UTC-14:00" } }),
        &cookie,
    )
    .await;
    let html = body_text(get_con_cookie(&p.app, "/panel", &cookie).await).await;
    assert!(
        html.contains(r#"<option value="UTC-14:00" selected"#),
        "{html}"
    );
}

/// Migración al arrancar: un `UTC` guardado por la versión anterior (era lo
/// que mostraba el selector por defecto) se quita una sola vez; un `UTC`
/// elegido después se respeta y cualquier otra zona no se toca.
#[tokio::test]
async fn migracion_zona_utc_por_defecto() {
    use panel::ui::charts::Zona;
    let p = PanelPrueba::nuevo().arrancar().await;
    let db = &p.state.db;
    let dir = p.state.cfg.db_path.parent().unwrap();
    let arrancar = || crate::comun::estado((*p.state.cfg).clone(), dir);
    // Base de datos de la versión anterior: sin la marca de la migración.
    let anterior = |zona: &'static str| async move {
        sqlx::query("DELETE FROM ajustes_instancia WHERE clave = ?")
            .bind(claves::MIGRACION_ZONA_UTC)
            .execute(db)
            .await
            .unwrap();
        instancia::escribir(db, claves::ZONA_HORARIA, &json!(zona))
            .await
            .unwrap();
    };

    // `UTC` sin la marca: se quita (la peninsular) y queda la marca.
    anterior("UTC").await;
    let s = arrancar().await;
    assert_eq!(s.zona(), Zona::Peninsular);
    assert_eq!(instancia::leer(db, claves::ZONA_HORARIA).await, None);
    assert!(
        instancia::leer(db, claves::MIGRACION_ZONA_UTC)
            .await
            .is_some()
    );

    // Un `UTC` guardado después sobrevive a otro arranque.
    instancia::escribir(db, claves::ZONA_HORARIA, &json!("UTC"))
        .await
        .unwrap();
    let s = arrancar().await;
    assert_eq!(s.zona(), Zona::Fija(0));
    assert_eq!(
        instancia::leer(db, claves::ZONA_HORARIA).await,
        Some(json!("UTC"))
    );

    // Otra zona sin la marca: no se toca.
    for zona in ["Atlantic/Canary", "UTC+01:00", "Europe/Madrid"] {
        anterior(zona).await;
        arrancar().await;
        assert_eq!(
            instancia::leer(db, claves::ZONA_HORARIA).await,
            Some(json!(zona)),
            "{zona}"
        );
        assert!(
            instancia::leer(db, claves::MIGRACION_ZONA_UTC)
                .await
                .is_some()
        );
    }
}
