//! La copia de la configuración, por el cliente: guardar, generar y descargar.

use super::*;

/// El cliente hace lo de la web, en orden: guardar, generar y descargar.
#[tokio::test]
async fn el_cliente_guarda_genera_y_descarga() {
    let sim = start().await;
    let c = client(&sim, Duration::from_secs(5));
    let copia = c.copia_de_configuracion().await.unwrap();
    assert!(copia.nombre.starts_with("config_"), "{}", copia.nombre);
    assert!(copia.datos.starts_with(b"ASP_CM"));
    let w = sim.control.writes();
    assert_eq!(
        w,
        vec![
            (
                "cbSaveConfig".to_owned(),
                vec![("save".to_owned(), "1".to_owned())]
            ),
            (
                "cbSaveConfig".to_owned(),
                vec![("backup".to_owned(), "1".to_owned())]
            ),
        ]
    );
    // El fichero pedido es el que dio `backup=1`.
    assert_eq!(sim.control.copias_descargadas(), vec![copia.nombre.clone()]);
    // La depuración no enseña el contenido.
    assert!(!format!("{copia:?}").contains("ASP_CM"));
}

/// Un fichero mayor que el tope no se descarga a medias: error.
#[tokio::test]
async fn una_copia_enorme_es_error() {
    let sim = start().await;
    let c = client(&sim, Duration::from_secs(5));
    let mut grande = b"ASP_CM".to_vec();
    grande.resize(hgu::client::TOPE_COPIA + 1, b'x');
    sim.control.fijar_copia(grande);
    let e = c.copia_de_configuracion().await.unwrap_err();
    assert!(e.to_string().contains("demasiado"), "{e}");
}
