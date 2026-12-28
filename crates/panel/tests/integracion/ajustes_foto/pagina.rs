//! La página `/settings/baseline` en el HTML del servidor.

use super::*;

#[tokio::test]
async fn foto_de_partida_no_es_un_tema() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let sin_foto = &es("ajustes-foto-sin-foto");
    let sin_diferencias = &es("ajustes-foto-sin-diferencias");
    // Sin foto: la página lo explica y los temas no la enlazan.
    let sin = html(&p, &cookie, RUTA).await;
    assert!(sin.contains(&es("ajustes-foto-titulo")), "su título");
    assert!(!sin.contains(&es("comun-no-encontrada")), "no es un tema");
    assert!(sin.contains(sin_foto), "explica que no hay foto");
    assert!(!sin.contains(sin_diferencias));

    tomar_foto(&p).await;
    let igual = html(&p, &cookie, RUTA).await;
    assert!(igual.contains(sin_diferencias), "sin diferencias");
    assert!(!igual.contains(sin_foto));
    assert!(!igual.contains("<table"), "sin tabla vacía");

    cambiar_upnp(&p, &cookie, true).await;
    let cambiada = html(&p, &cookie, RUTA).await;
    assert!(!cambiada.contains(sin_diferencias));
    for clave in [
        "ajuste-puertos-upnp-titulo",
        "ajustes-foto-al-instalar",
        "ajustes-foto-volver",
    ] {
        assert!(cambiada.contains(&es(clave)), "{clave}");
    }
    for texto in ["Puertos", "Ahora"] {
        assert!(cambiada.contains(texto), "{texto}");
    }
    // Ningún nombre de la API a la vista.
    let api = regex::Regex::new(r"\bcb[A-Z][A-Za-z]+|adm_state|\w+\.asp\b").unwrap();
    let (fuera, _) = partir(&cambiada, "<script", "</script>");
    assert!(!api.is_match(&fuera), "{:?}", api.find(&fuera));
    // Sin sesión, al login.
    let resp = crate::comun::get(&p.app, RUTA).await;
    assert!(resp.status().is_redirection(), "{}", resp.status());
}
