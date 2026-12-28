//! La página de un tema de una sola lectura (`leer_tema`): elementos con su
//! estado, resumen, recomendación principal y lecturas que fallan solas.

use crate::comun::{PanelPrueba, es, leer, ok, sesion};
use serde_json::{Value, json};

/// Elemento `id` de la página.
fn elemento<'a>(pagina: &'a Value, id: &str) -> &'a Value {
    pagina["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == id)
        .unwrap_or_else(|| panic!("falta el elemento {id}: {pagina}"))
}

#[tokio::test]
async fn pagina_wifi_con_las_redes_apagadas() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let pagina = leer(&p, &cookie, "wifi").await;
    let ids: Vec<&str> = pagina["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["red-24", "red-5", "invitados", "radio-24", "radio-5"]);
    for red in ["red-24", "red-5", "invitados"] {
        let e = elemento(&pagina, red);
        assert_eq!(e["estado"], "apagada", "{e}");
        assert_eq!(e["texto_estado"], "Apagada", "{e}");
        assert_eq!(e["lectura"], "Leido", "{e}");
        assert_eq!(e["interruptor"]["encendido"], false, "{e}");
        assert_eq!(e["interruptor"]["campo"], "activa", "{e}");
        // Encenderla no corta nada: el interruptor no pregunta antes.
        assert!(e["interruptor"]["efecto"].is_null(), "{e}");
        // Seguridad, contraseña, visible, canal y ancho (en invitados, las
        // otras redes de invitados), aislamiento y conectados (ninguno en
        // las fixtures).
        assert_eq!(e["datos"].as_array().unwrap().len(), 6, "{e}");
        let conectados = e["datos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["clave"] == "ajustes-dato-conectados")
            .unwrap_or_else(|| panic!("{e}"));
        assert_eq!(conectados["valor"], json!({ "Texto": "0" }));
        assert_eq!(e["ajustes"].as_array().unwrap().len(), 2, "{e}");
        assert!(
            e["ssid"].as_str().is_some_and(|s| s.starts_with("RED-")),
            "{e}"
        );
        assert!(
            e["acciones"]
                .as_array()
                .unwrap()
                .contains(&json!("quitar_wps")),
            "{e}"
        );
    }
    for radio in ["radio-24", "radio-5"] {
        let e = elemento(&pagina, radio);
        assert_eq!(e["estado"], "atencion", "{e}");
        assert_eq!(e["texto_estado"], "Encendida, sin redes", "{e}");
        assert_eq!(e["interruptor"]["encendido"], true, "{e}");
        // Apagarla corta la WiFi de su banda: pregunta antes.
        assert_eq!(e["interruptor"]["efecto"], "efecto-wifi_corte", "{e}");
        assert!(e["ssid"].is_null(), "{e}");
        assert!(e["pie"]["nota"].as_str().is_some(), "{e}");
        // Ninguna acción de las redes se aplica a una radio.
        assert_eq!(e["acciones"], json!([]), "{e}");
    }
    let acciones: Vec<&str> = pagina["acciones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        acciones,
        [
            "encender",
            "apagar",
            "quitar_wps",
            "ocultar_nombre",
            "mostrar_nombre",
            "aislar"
        ]
    );
}

#[tokio::test]
async fn pagina_con_lectura_fallida() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    p.sim
        .control
        .fail_reads_con("cbGetWifiAccPt", "dpm_cfg_wifi_acc_pt_id", "1", true);
    let pagina = leer(&p, &cookie, "wifi").await;
    let red5 = elemento(&pagina, "red-5");
    let motivo = red5["lectura"]["SinLeer"]
        .as_str()
        .unwrap_or_else(|| panic!("{red5}"));
    assert!(!motivo.is_empty() && !motivo.contains("cbGet"), "{motivo}");
    assert_eq!(red5["estado"], "peligro", "{red5}");
    assert_eq!(red5["texto_estado"], "Sin leer", "{red5}");
    assert!(red5["interruptor"].is_null(), "{red5}");
    assert_eq!(red5["datos"], json!([]), "{red5}");
    assert!(red5["recomendacion"].is_null(), "{red5}");
    assert_eq!(red5["acciones"], json!([]), "{red5}");
    for id in ["red-24", "invitados", "radio-24", "radio-5"] {
        let e = elemento(&pagina, id);
        assert_eq!(e["lectura"], "Leido", "{e}");
        assert_ne!(e["estado"], "peligro", "{e}");
    }
    assert!(
        !elemento(&pagina, "red-24")["acciones"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

/// «Volver a leer» (`fresca`) no sale de la caché corta; sin ella, sí. La
/// página dice cuánto hace que se leyó lo que enseña.
#[tokio::test]
async fn volver_a_leer_sin_la_cache() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let ssid = |pagina: &Value| elemento(pagina, "red-5")["ssid"].clone();
    let primera = leer(&p, &cookie, "wifi").await;
    assert!(
        primera["leido_hace_s"].as_u64().unwrap() < 5,
        "{}",
        primera["leido_hace_s"]
    );
    // Otro cambia el router (la web del operador): sin escribir desde el
    // panel, la caché sigue valiendo.
    let antes = ssid(&primera);
    let otro = hgu::Client::new(hgu::ClientConfig::new(
        &p.sim.base_url,
        crate::comun::USER,
        crate::comun::PASS,
    ));
    otro.write(
        "wifi.asp",
        "cbSetWifiAccPt",
        &[("dpm_cfg_wifi_acc_pt_id", "1"), ("ssid", "RED-8")],
    )
    .await
    .unwrap();
    let cacheada = ok(&p, "get_topic", json!({ "tema": "wifi" }), &cookie).await;
    assert_eq!(ssid(&cacheada), antes);
    let fresca = ok(
        &p,
        "get_topic",
        json!({ "tema": "wifi", "fresca": true }),
        &cookie,
    )
    .await;
    assert_eq!(ssid(&fresca), json!("RED-8"));
}

/// Con IPv6 apagado en casa, los anuncios no se recomiendan: la tarjeta de
/// IPv6 no pide nada (su recomendación solo vale con IPv6 encendido).
#[tokio::test]
async fn ipv6_apagado_sin_recomendacion_de_anuncios() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let pagina = leer(&p, &cookie, "red_local").await;
    let ipv6 = elemento(&pagina, "ipv6");
    assert_eq!(ipv6["interruptor"]["encendido"], false, "{ipv6}");
    assert!(ipv6["recomendacion"].is_null(), "{ipv6}");
    let como = es("ajustes-estado-como-se-recomienda");
    assert_eq!(ipv6["texto_estado"], como, "{ipv6}");
    let anuncios = ipv6["ajustes"][0]["campos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "anuncios")
        .unwrap();
    assert!(anuncios["recomendado"].is_null(), "{anuncios}");
}
