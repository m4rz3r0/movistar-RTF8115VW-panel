//! Retomar al arrancar los cambios que quedaron a medias.

use super::*;
use crate::comun::ConfirmarLigado;

/// La lectura de las reservas.
const LEASES_LEIDAS: &str = "cbDhcpV4SvrPoolGetStatic";

#[tokio::test]
async fn reanuda_tras_reinicio() {
    let p = panel_rapido(Duration::from_millis(500)).await;
    let lento = Tiempos {
        bajo: Duration::from_secs(60),
        ..tiempos_rapidos()
    };
    let a = gestor(&p, lento).await;
    let prep = a.preparar(lease0("192.168.1.80")).await.unwrap();
    let id = a
        .confirmar_ligado(&prep.token, None, "admin")
        .await
        .unwrap();
    assert_eq!(a.cambio(id).await.unwrap().estado, Estado::Vigilando);
    // El proceso muere a mitad de la vigilancia.
    a.detener();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(a.cambio(id).await.unwrap().estado, Estado::Vigilando);

    let b = ChangeManager::new(p.state.clone(), tiempos_rapidos());
    b.reanudar_pendientes().await;
    assert_eq!(b.activo(), Some(id));
    let c = esperar_estado(&b, id, Estado::Aplicado).await;
    let nota = c.nota.unwrap();
    assert!(
        Nota::texto(&nota, Idioma::Es).contains("reinicio del panel"),
        "{nota}"
    );
    assert!(
        Nota::texto(&nota, Idioma::En).contains("panel restarted"),
        "{nota}"
    );
    assert_eq!(ip_de_lease(&p, "0").await.as_deref(), Some("192.168.1.80"));
}

#[tokio::test]
async fn reanuda_y_marca_fallido_si_no_llego_a_aplicarse() {
    let p = panel_rapido(Duration::from_millis(500)).await;
    let lento = Tiempos {
        bajo: Duration::from_secs(60),
        ..tiempos_rapidos()
    };
    let a = gestor(&p, lento).await;
    let prep = a.preparar(lease0("192.168.1.80")).await.unwrap();
    let id = a
        .confirmar_ligado(&prep.token, None, "admin")
        .await
        .unwrap();
    a.detener();
    // El router vuelve a tener el valor anterior (p. ej. no llegó a guardarlo).
    p.state
        .hgu
        .write(
            "dhcp.asp",
            LEASES,
            &[
                (POOL, "0"),
                ("rtm_dhcpv4_svr_pool_static_id", "0"),
                ("ipv4_addr", "192.168.1.68"),
            ],
        )
        .await
        .unwrap();
    let b = ChangeManager::new(p.state.clone(), tiempos_rapidos());
    b.reanudar_pendientes().await;
    let c = b.cambio(id).await.unwrap();
    assert_eq!(c.estado, Estado::Fallido);
    assert!(crate::comun::legible(&c.error.unwrap()).contains("interrumpido antes de aplicar"));
    assert_eq!(b.activo(), None);
}

#[tokio::test]
async fn reanuda_con_la_wan_de_antes_del_cambio() {
    let p = panel_rapido(Duration::from_millis(500)).await;
    let lento = Tiempos {
        bajo: Duration::from_secs(60),
        ..tiempos_rapidos()
    };
    let a = gestor(&p, lento).await;
    let prep = a.preparar(lease0("192.168.1.80")).await.unwrap();
    let id = a
        .confirmar_ligado(&prep.token, None, "admin")
        .await
        .unwrap();
    a.detener();
    // El cambio tumbó la WAN y el panel se reinició: se vigila con la WAN de
    // antes (arriba), así que se revierte.
    p.sim.control.set_wan_up(false);
    let b = ChangeManager::new(p.state.clone(), tiempos_rapidos());
    b.reanudar_pendientes().await;
    let c = esperar_estado(&b, id, Estado::Revertido).await;
    assert!(crate::comun::legible(&c.error.unwrap()).contains("WAN"));
    assert_eq!(ip_de_lease(&p, "0").await.as_deref(), Some("192.168.1.68"));
}

/// Un cambio que un gestor dejó a medias al cortarse, y lo que se lee de él.
async fn a_medias() -> (Panel, i64) {
    let p = panel_rapido(Duration::from_millis(500)).await;
    let lento = Tiempos {
        bajo: Duration::from_secs(60),
        ..tiempos_rapidos()
    };
    let a = gestor(&p, lento).await;
    let prep = a.preparar(lease0("192.168.1.80")).await.unwrap();
    let id = a
        .confirmar_ligado(&prep.token, None, "admin")
        .await
        .unwrap();
    a.detener();
    (p, id)
}

/// Sin poder leer lo cambiado se vigila igual: con internet caído, se
/// revierte.
#[tokio::test]
async fn reanuda_y_vigila_aunque_no_se_pueda_leer() {
    let (p, id) = a_medias().await;
    p.sim.control.set_wan_up(false);
    p.sim.control.fail_reads(LEASES_LEIDAS, true);
    let paciente = Tiempos {
        alto: Duration::from_secs(60),
        ..tiempos_rapidos()
    };
    let b = ChangeManager::new(p.state.clone(), paciente);
    b.reanudar_pendientes().await;
    p.sim.control.fail_reads(LEASES_LEIDAS, false);
    let c = esperar_estado(&b, id, Estado::Revertido).await;
    assert!(crate::comun::legible(&c.error.unwrap()).contains("WAN"));
    assert_eq!(ip_de_lease(&p, "0").await.as_deref(), Some("192.168.1.68"));
}

/// Si el router tarda en contestar se le espera: lo que no llegó a aplicarse
/// no se da por aplicado.
#[tokio::test]
async fn reanuda_y_espera_a_que_el_router_conteste() {
    let (p, id) = a_medias().await;
    let de_antes = [
        (POOL, "0"),
        ("rtm_dhcpv4_svr_pool_static_id", "0"),
        ("ipv4_addr", "192.168.1.68"),
    ];
    let hgu = &p.state.hgu;
    hgu.write("dhcp.asp", LEASES, &de_antes).await.unwrap();
    p.sim.control.fail_reads(LEASES_LEIDAS, true);
    let paciente = Tiempos {
        bajo: Duration::from_secs(60),
        ..tiempos_rapidos()
    };
    let b = ChangeManager::new(p.state.clone(), paciente);
    let leidas = || {
        let r = p.sim.control.reads();
        r.iter().filter(|(f, _)| f == LEASES_LEIDAS).count()
    };
    let antes = leidas();
    tokio::join!(b.reanudar_pendientes(), async {
        esperar_hasta(Duration::from_secs(20), "lecturas fallidas", async || {
            leidas() > antes + 1
        })
        .await;
        p.sim.control.fail_reads(LEASES_LEIDAS, false);
    });
    let c = b.cambio(id).await.unwrap();
    assert_eq!(c.estado, Estado::Fallido);
    assert!(crate::comun::legible(&c.error.unwrap()).contains("interrumpido antes de aplicar"));
}

#[tokio::test]
async fn confirmar_espera_a_que_se_retome_lo_pendiente_y_se_encola() {
    let p = panel_rapido(Duration::from_millis(500)).await;
    let lento = Tiempos {
        bajo: Duration::from_secs(60),
        ..tiempos_rapidos()
    };
    let a = gestor(&p, lento).await;
    let prep = a.preparar(lease0("192.168.1.80")).await.unwrap();
    let pendiente = a
        .confirmar_ligado(&prep.token, None, "admin")
        .await
        .unwrap();
    a.detener();

    let b = ChangeManager::new(p.state.clone(), tiempos_rapidos());
    let otro = b
        .preparar(req("cbSetUpnpCfg", None, &[("adm_state", "1")]))
        .await
        .unwrap();
    let (r, ()) = tokio::join!(b.confirmar_ligado(&otro.token, None, "admin"), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        b.reanudar_pendientes().await;
    });
    // El cambio nuevo esperó, el retomado se quedó el hueco y el nuevo
    // espera en la cola hasta que el retomado queda aplicado.
    let id = r.unwrap();
    assert_eq!(b.activo(), Some(pendiente));
    assert_eq!(b.en_cola(), vec![id]);
    esperar_estado(&b, pendiente, Estado::Aplicado).await;
    esperar_estado(&b, id, Estado::Aplicado).await;
}
