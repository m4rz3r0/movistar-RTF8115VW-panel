//! Deshacer un cambio de ajustes y sus errores.

use super::*;

/// `deshacer_ajuste` del cambio `id`: estado y cuerpo.
async fn deshacer(p: &Panel, cookie: &str, id: i64) -> (u16, String) {
    llamar(p, "undo_setting", json!({ "cambio": id }), Some(cookie)).await
}

#[tokio::test]
async fn deshacer_en_vigilancia_da_400() {
    let (p, cookie) = panel_vigilando().await;
    let g = resumen(
        &p,
        &cookie,
        "wifi.red_24",
        json!({ "nombre": "casa-nueva" }),
    )
    .await;
    let id = confirmar(&p, &cookie, &g, &[]).await;
    let (status, body) = deshacer(&p, &cookie, id).await;
    assert_eq!(status, 400, "{body}");
    assert!(body.contains(&es("ajustes-error-no-deshacer")), "{body}");
}

/// Espejo de puerto: encenderlo sin elegir la toma escribiría la toma 0. El
/// servidor lo rechaza (400, en el idioma de la petición, junto a la toma) y
/// lo acepta con la toma; la vista lleva la regla para la página.
#[tokio::test]
async fn espejo_sin_toma_da_400() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let tema = leer(&p, &cookie, "sistema").await;
    let espejo = campo(ajuste(&tema, "sistema.diagnostico"), "espejo");
    assert_eq!(
        espejo["requiere"],
        json!({ "campo": "puerto", "cuando": "true" }),
        "{espejo}"
    );
    let (status, body) = preparar_ajuste(
        &p,
        &cookie,
        "sistema.diagnostico",
        json!({ "espejo": "true" }),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    // Junto a la toma, que falta, y nombrando el campo que la pide.
    let puerto = es("ajuste-sistema-diagnostico-puerto");
    let espejo = es("ajuste-sistema-diagnostico-espejo");
    let motivo = es_con("ajustes-error-requiere", &[("campo", espejo.into())]);
    assert!(body.contains(&format!("{puerto}: {motivo}")), "{body}");
    assert!(p.sim.control.writes().is_empty());
    // Apagarlo no exige toma; encenderlo con ella, sí vale.
    let (status, body) = preparar_ajuste(
        &p,
        &cookie,
        "sistema.diagnostico",
        json!({ "espejo": "true", "puerto": "puerto_2" }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
}
