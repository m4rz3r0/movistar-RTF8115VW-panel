//! Secretos en el Historial: solo en el detalle de su cambio.

use super::*;

/// El detalle de un cambio del Historial trae, al desplegarlo, el valor
/// anterior y el nuevo de cada secreto (descifrados solo para ese cambio,
/// con `no-store`); la lista del Historial no los trae nunca.
#[tokio::test]
async fn detalle_de_un_cambio_con_sus_secretos() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    escribir_punto(&p, "1", &[("key_phrase", CLAVE_1)]).await;
    let id = cambiar_clave_5(&p, &cookie, CLAVE_2).await;
    let h = ok(&p, "history", json!({ "pagina": 1 }), &cookie)
        .await
        .to_string();
    assert!(!h.contains(CLAVE_1) && !h.contains(CLAVE_2), "{h}");
    let (status, cache, body) =
        llamada(&p, "change_secrets", json!({ "cambio": id }), &cookie).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(cache, "no-store");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        v,
        json!([{ "orden": 0, "nombre": "key_phrase", "antes": CLAVE_1, "despues": CLAVE_2,
                 "tapado": false }]),
        "{v}"
    );
    // Sin sesión, nada; un cambio que no existe, vacío.
    let (status, _) = llamar(&p, "change_secrets", json!({ "cambio": id }), None).await;
    assert_eq!(status, 401);
    assert_eq!(
        ok(&p, "change_secrets", json!({ "cambio": id + 50 }), &cookie).await,
        json!([])
    );
    let filas: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM reveals")
        .fetch_one(&p.state.db)
        .await
        .unwrap();
    assert_eq!(filas, 0);
}
