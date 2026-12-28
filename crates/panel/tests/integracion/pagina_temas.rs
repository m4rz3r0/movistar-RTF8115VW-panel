//! Teléfono: nada en la página borra la clave de la línea.

use crate::comun::{Panel, PanelPrueba, leer, sesion};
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

/// Ids de los elementos de la página, en orden.
fn ids(pagina: &Value) -> Vec<&str> {
    pagina["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect()
}

/// Escribe en el simulador como lo haría el router (otro que no es el
/// panel) y olvida la caché de lecturas.
async fn escribir(p: &Panel, pagina: &str, funcion: &str, pares: &[(&str, &str)]) {
    p.state.hgu.write(pagina, funcion, pares).await.unwrap();
    p.state.lecturas.invalidar();
}

/// La línea de teléfono se guarda reenviando una clave que el router no
/// deja leer: ni la tarjeta ni la barra preparan un cambio sin ella (se
/// cambia desde su detalle, que la pide).
#[tokio::test]
async fn telefono_sin_atajos_que_borren_la_clave() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    escribir(
        &p,
        "voiceadvance.asp",
        "cbSetVoiceLine",
        &[("interwork_id", "0"), ("adm_state", "0")],
    )
    .await;
    let pagina = leer(&p, &cookie, "telefono").await;
    assert_eq!(
        ids(&pagina),
        ["linea", "llamadas", "servidores", "fax-y-modem"]
    );
    let linea = elemento(&pagina, "linea");
    assert_eq!(linea["estado"], "apagada", "{linea}");
    assert!(linea["interruptor"].is_null(), "{linea}");
    assert!(linea["recomendacion"].is_null(), "{linea}");
    // Las acciones del tema (el teléfono por internet) no valen para ella.
    assert_eq!(linea["acciones"], json!([]), "{linea}");
}
