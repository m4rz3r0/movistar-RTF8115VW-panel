//! Contraseña del router aplicada justo al agotarse el plazo del panel.

use crate::comun::{PASS, Panel, es};
use crate::contrasena_router::{
    NUEVA, cambiar, contrasena_guardada, entra, preparado, ultima_fila,
};
use std::time::Duration;

/// Inicios de sesión con el router desde el cambio hasta que se agota el
/// plazo (de 300 ms, un solo reintento): nueva, anterior y la nueva otra
/// vez. El siguiente, la comprobación final con la anterior, ya la ve
/// aplicada: como un router que la aplica justo después del plazo.
const INICIOS_HASTA_EL_PLAZO: u32 = 3;

/// `preparado` con el plazo corto y el router que aplica la nueva al acabar
/// el plazo.
async fn con_plazo() -> (Panel, String) {
    let (mut p, cookie) = preparado().await;
    p.state.plazo_rechazada = Duration::from_millis(300);
    p.app = panel::build_router(p.state.clone());
    p.sim
        .control
        .modify_pwd_tras_inicios(INICIOS_HASTA_EL_PLAZO);
    (p, cookie)
}

/// Al agotar el plazo la anterior ya no entra y la nueva sí: se guarda la
/// nueva, no se da por rechazada.
#[tokio::test]
async fn contrasena_router_aplicada_al_acabar_el_plazo_se_guarda() {
    let (p, cookie) = con_plazo().await;
    let (status, body) = cambiar(&p, &cookie, NUEVA).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(contrasena_guardada(&p).await, NUEVA);
    assert!(entra(&p, NUEVA).await);
    assert!(!entra(&p, PASS).await);
    assert_eq!(ultima_fila(&p).await.1, "aplicado");
    // El panel entra con la nueva.
    p.sim.control.invalidate_sessions();
    hgu::read::summary(&p.state.hgu).await.unwrap();
}

/// Al agotar el plazo no entra ni la anterior ni la nueva: se vuelve a poner
/// la anterior, como cuando no entra ninguna desde el principio.
#[tokio::test]
async fn contrasena_router_sin_ninguna_al_acabar_el_plazo_restaura() {
    let (p, cookie) = con_plazo().await;
    p.sim.control.login_falla_con(NUEVA);
    let (status, body) = cambiar(&p, &cookie, NUEVA).await;
    assert_eq!(status, 502, "{body}");
    let motivo = es("contrasena-router-error-restaurada");
    assert!(body.contains(&motivo), "{body}");
    assert!(entra(&p, PASS).await);
    assert_eq!(contrasena_guardada(&p).await, PASS);
    assert_eq!(ultima_fila(&p).await.1, "fallido");
    p.sim.control.invalidate_sessions();
    hgu::read::summary(&p.state.hgu).await.unwrap();
}

/// Mientras espera a que el router aplique la nueva, el panel no la prueba
/// cada segundo: al segundo y al acabar el plazo, para no acercarse al bloqueo
/// por intentos del router (a los 8 en el RTF8316VW).
#[tokio::test]
async fn contrasena_router_pocos_reintentos_con_la_nueva() {
    let (mut p, cookie) = preparado().await;
    p.state.plazo_rechazada = Duration::from_millis(3500);
    p.app = panel::build_router(p.state.clone());
    p.sim.control.modify_pwd_sin_efecto();
    let antes = p.sim.control.inicios_fallidos();
    let (status, body) = cambiar(&p, &cookie, NUEVA).await;
    assert_eq!(status, 502, "{body}");
    // La primera prueba con la nueva y los dos reintentos.
    assert_eq!(p.sim.control.inicios_fallidos() - antes, 3);
    assert_eq!(contrasena_guardada(&p).await, PASS);
}
