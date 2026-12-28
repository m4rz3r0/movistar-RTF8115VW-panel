//! Usuarios de la web del router: la lista y quién entra.

use super::*;

/// La página básica solo admite el usuario fijo de la web: otro usuario de la
/// lista, aun con su contraseña, no entra por ella.
#[tokio::test]
async fn el_login_basico_solo_admite_el_usuario_de_la_web() {
    let sim = start().await;
    let otro = Client::new(ClientConfig::new(
        &sim.base_url,
        "invitado1",
        "clave-de-prueba-1",
    ));
    assert!(matches!(
        hgu::read::summary(&otro).await,
        Err(Error::Auth(_))
    ));
}

/// La lista tal como la da el router: nombre y papel seguidos.
#[tokio::test]
async fn lista_de_usuarios() {
    let sim = start().await;
    let c = client(&sim, Duration::from_secs(5));
    let n = c.call("cbGetUserList", &[]).await.unwrap();
    let de = |tag: &str| -> Vec<&str> {
        let hojas = n.children.iter().filter(|h| h.tag == tag);
        hojas.map(|h| h.text.as_str()).collect()
    };
    assert_eq!(de("UserName"), ["operador01", USER, "invitado1"]);
    assert_eq!(de("UserRole"), ["system", "admin", "user"]);
}
