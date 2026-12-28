//! Pruebas del sondeo en segundo plano contra `router-sim`, con intervalos
//! cortos.
//!
//! No dependen de lo que tarde la máquina: ninguna lectura caduca, el router
//! que no contesta es una dirección que rechaza la conexión ([`callar`]) y lo
//! que tiene que pasar se espera hasta [`PLAZO`].

use crate::comun::{Panel, PanelPrueba, esperar_hasta};
use panel::{
    poller::{Poller, PollerConfig, PollerHandle},
    series::{self, Rango},
};
use std::time::{Duration, Instant};

/// Lo más que se espera a algo que tiene que pasar.
const PLAZO: Duration = Duration::from_secs(60);
/// Segundos que puede adelantarse la hora del arranque: se calcula con la del
/// principio del ciclo, y la lectura puede tardar.
const MARGEN: i64 = 10;

/// Sondeo rápido: 50 ms entre lecturas, 200 ms para hosts/WiFi, espera
/// máxima de 400 ms tras errores.
fn config() -> PollerConfig {
    PollerConfig {
        fast: Duration::from_millis(50),
        slow: Duration::from_millis(200),
        backoff_max: Duration::from_millis(400),
        auth_retry: Duration::from_secs(1),
        compact_every: Duration::from_millis(200),
    }
}

/// Arranca el sondeo y espera la primera instantánea completa.
async fn sondeo(p: &mut Panel) -> PollerHandle {
    sondeo_con(p, config()).await
}

/// `sondeo` con los intervalos `intervalos`.
async fn sondeo_con(p: &mut Panel, intervalos: PollerConfig) -> PollerHandle {
    p.state.hgu = hgu::Client::new(cliente(&p.sim.base_url));
    let h = Poller::spawn_with(p.state.clone(), intervalos);
    esperar_hasta(
        PLAZO,
        "primera instantánea con datos de 60 s",
        async || h.latest().is_some_and(|s| s.slow_at.is_some()),
    )
    .await;
    h
}

fn cliente(url: &str) -> hgu::ClientConfig {
    let mut cfg = hgu::ClientConfig::new(url, crate::comun::USER, crate::comun::PASS);
    cfg.timeout = PLAZO;
    cfg.min_gap = Duration::from_millis(1);
    cfg
}

/// El router deja de contestar: cada lectura falla en el acto (en el puerto 1
/// no escucha nadie), sin esperar a que caduque.
async fn callar(p: &Panel) {
    p.state
        .hgu
        .reconfigurar(cliente("http://127.0.0.1:1"))
        .await;
}

/// El router vuelve a contestar.
async fn hablar(p: &Panel) {
    p.state.hgu.reconfigurar(cliente(&p.sim.base_url)).await;
}

async fn eventos_wan(p: &Panel) -> Vec<(i64, Option<i64>)> {
    sqlx::query_as("SELECT desde, hasta FROM wan_events ORDER BY id")
        .fetch_all(&p.state.db)
        .await
        .unwrap()
}

#[tokio::test]
async fn poller_lee_estado_y_guarda_muestras() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let h = sondeo(&mut p).await;
    let s = h.latest().unwrap();
    assert_eq!(s.summary.model, "RTF8115VW");
    assert!(s.wan.iter().any(|w| w.name == "ip2" && w.up));
    assert!(s.counters.iter().any(|c| c.name == "ip2"));
    assert!(!s.hosts.is_empty());
    assert!(!s.leases.is_empty());
    assert!(!s.statics.is_empty());
    assert_eq!(s.wifi.radios.len(), 2);
    assert_eq!(s.tr69_activo, Some(true));
    assert_eq!(s.error, None);
    esperar_hasta(PLAZO, "sondeo sano", async || h.healthy()).await;

    // La muestra se guarda después de enseñar la instantánea.
    let muestras = async || series::query(&p.state.db, Rango::Hora).await.unwrap();
    let activos = s.hosts.iter().filter(|h| h.active).count();
    let activos = Some(u32::try_from(activos).unwrap());
    esperar_hasta(PLAZO, "muestra con los dispositivos", async || {
        muestras().await.iter().any(|m| m.clients == activos)
    })
    .await;
    let muestras = muestras().await;
    let ultima = muestras.last().unwrap();
    assert!(ultima.wan_up);
    assert!(ultima.ram_used_pct > 0.0 && ultima.ram_used_pct < 100.0);
}

#[tokio::test]
async fn poller_registra_corte_wan() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let _h = sondeo(&mut p).await;
    assert!(eventos_wan(&p).await.is_empty());

    p.sim.control.set_wan_up(false);
    esperar_hasta(PLAZO, "no hay corte", async || {
        let ev = eventos_wan(&p).await;
        if !ev.is_empty() {
            assert_eq!(ev.len(), 1);
            assert_eq!(ev[0].1, None);
        }
        !ev.is_empty()
    })
    .await;
    let cortes = series::cortes(&p.state.db, Rango::Hora).await.unwrap();
    assert_eq!(cortes.len(), 1);
    assert_eq!(cortes[0].hasta, None);
    let caidas: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM samples_raw WHERE wan_up = 0")
        .fetch_one(&p.state.db)
        .await
        .unwrap();
    assert!(caidas >= 1);

    p.sim.control.set_wan_up(true);
    esperar_hasta(PLAZO, "el corte no se cierra", async || {
        let ev = eventos_wan(&p).await;
        assert_eq!(ev.len(), 1, "{ev:?}");
        if let Some(hasta) = ev[0].1 {
            assert!(hasta >= ev[0].0);
        }
        ev[0].1.is_some()
    })
    .await;
    let cortes = series::cortes(&p.state.db, Rango::Hora).await.unwrap();
    assert_eq!(cortes.len(), 1);
    assert!(cortes[0].hasta.is_some());
}

#[tokio::test]
async fn poller_backoff_si_router_no_responde() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let h = sondeo(&mut p).await;
    let pausa = h.pause().await;
    let antes = h.latest().unwrap();
    callar(&p).await;
    let inicio = Instant::now();
    pausa.resume();
    // Con espera creciente, entre los cuatro primeros fallos pasan al menos
    // 100, 200 y 400 ms; sin ella serían 50 cada vez.
    esperar_hasta(PLAZO, "cuatro fallos", async || h.failures() >= 4).await;
    let pasado = inicio.elapsed();
    assert!(pasado >= Duration::from_millis(700), "{pasado:?}");
    assert!(!h.healthy());
    let s = h.latest().unwrap();
    assert!(s.error.is_some());
    // Se conservan los últimos datos y su hora.
    assert_eq!(s.at, antes.at);
    assert_eq!(s.summary, antes.summary);

    hablar(&p).await;
    esperar_hasta(PLAZO, "recuperación", async || {
        h.healthy() && h.latest().unwrap().error.is_none() && h.failures() == 0
    })
    .await;
}

/// Corte con su causa: `(desde, hasta, motivo, reinicio)`.
type Corte = (i64, Option<i64>, String, Option<i64>);

async fn cortes_con_causa(p: &Panel) -> Vec<Corte> {
    sqlx::query_as("SELECT desde, hasta, motivo, reinicio FROM wan_events ORDER BY id")
        .fetch_all(&p.state.db)
        .await
        .unwrap()
}

/// Reinicia el router del simulador (`SysUptime` vuelve a cero).
async fn reiniciar(p: &Panel) {
    p.state
        .hgu
        .write("reboot.asp", "cbReboot", &[])
        .await
        .unwrap();
}

/// Mientras el router no contesta (varios fallos seguidos) hay un corte
/// abierto «sin respuesta» desde el primer fallo; se cierra al volver.
#[tokio::test]
async fn poller_registra_router_sin_respuesta() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let h = sondeo(&mut p).await;
    let visto = h.latest().unwrap().at;

    callar(&p).await;
    esperar_hasta(PLAZO, "corte abierto", async || {
        cortes_con_causa(&p).await.iter().any(|c| c.1.is_none())
    })
    .await;
    let ev = cortes_con_causa(&p).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].2, "sin_respuesta", "{ev:?}");
    assert!(ev[0].0 >= visto, "{ev:?}");
    assert!(h.failures() >= 2);

    hablar(&p).await;
    esperar_hasta(PLAZO, "corte cerrado", async || {
        cortes_con_causa(&p).await[0].1.is_some()
    })
    .await;
    let ev = cortes_con_causa(&p).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!((ev[0].2.as_str(), ev[0].3), ("sin_respuesta", None));
    assert!(ev[0].1.unwrap() >= ev[0].0);
    let cortes = series::cortes(&p.state.db, Rango::Hora).await.unwrap();
    assert_eq!(cortes.len(), 1);
}

/// Un fallo suelto no es un corte.
#[tokio::test]
async fn poller_un_fallo_suelto_no_es_corte() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    // Solo lee cuando se le despierta: así el segundo intento no llega antes
    // de que el router vuelva.
    let h = sondeo_con(
        &mut p,
        PollerConfig {
            fast: Duration::from_secs(600),
            backoff_max: Duration::from_secs(600),
            ..config()
        },
    )
    .await;
    callar(&p).await;
    h.despertar();
    esperar_hasta(PLAZO, "un fallo", async || h.failures() == 1).await;
    hablar(&p).await;
    h.despertar();
    esperar_hasta(PLAZO, "recuperación", async || {
        h.failures() == 0 && h.latest().unwrap().error.is_none()
    })
    .await;
    assert!(cortes_con_causa(&p).await.is_empty());
}

/// El router se reinicia mientras no contesta: el corte queda como reinicio,
/// con la hora en que volvió a arrancar.
#[tokio::test]
async fn poller_registra_reinicio_tras_no_contestar() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let h = sondeo(&mut p).await;
    let pausa = h.pause().await;
    let antes = series::now();
    reiniciar(&p).await;
    let despues = series::now();
    callar(&p).await;
    pausa.resume();
    esperar_hasta(PLAZO, "corte abierto", async || {
        cortes_con_causa(&p).await.iter().any(|c| c.1.is_none())
    })
    .await;
    hablar(&p).await;
    esperar_hasta(PLAZO, "corte cerrado", async || {
        cortes_con_causa(&p).await[0].1.is_some()
    })
    .await;
    let ev = cortes_con_causa(&p).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].2, "reinicio", "{ev:?}");
    let encendido = ev[0].3.expect("hora del arranque");
    assert!(
        (antes - MARGEN..=despues + 2).contains(&encendido),
        "{encendido} frente a {antes}..{despues}"
    );
}

/// Un reinicio sin fallos que lo vean (el sondeo en pausa): se registra de
/// la última lectura a la primera tras el arranque.
#[tokio::test]
async fn poller_registra_reinicio_sin_fallos() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let h = sondeo(&mut p).await;
    let pausa = h.pause().await;
    let visto = h.latest().unwrap().at;
    reiniciar(&p).await;
    pausa.resume();
    esperar_hasta(PLAZO, "reinicio registrado", async || {
        !cortes_con_causa(&p).await.is_empty()
    })
    .await;
    let ev = cortes_con_causa(&p).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    let (desde, hasta, motivo, encendido) = &ev[0];
    assert_eq!(motivo, "reinicio");
    assert_eq!(*desde, visto);
    assert!(hasta.is_some_and(|h| h >= *desde), "{ev:?}");
    assert!(encendido.is_some_and(|e| e >= visto - MARGEN), "{ev:?}");
    // Las lecturas siguientes no lo repiten.
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(cortes_con_causa(&p).await.len(), 1);
}

#[tokio::test]
async fn pausa_espera_al_ciclo_en_curso_y_detiene_el_sondeo() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let h = sondeo(&mut p).await;

    // Con el router colgado, el ciclo en curso no termina: `pause` tampoco.
    p.sim.control.set_unresponsive(true);
    esperar_hasta(PLAZO, "pause espera al ciclo", async || {
        let pausa = tokio::time::timeout(Duration::from_millis(100), h.pause());
        pausa.await.is_err()
    })
    .await;
    p.sim.control.set_unresponsive(false);
    let pausa = h.pause().await;

    // En pausa no hay peticiones.
    let leidas = p.sim.control.reads().len();
    tokio::time::sleep(Duration::from_millis(700)).await;
    assert_eq!(p.sim.control.reads().len(), leidas);

    pausa.resume();
    esperar_hasta(PLAZO, "sondeo reanudado", async || {
        p.sim.control.reads().len() > leidas
    })
    .await;
}

#[tokio::test]
async fn fallo_de_lectura_lenta_no_descarta_el_ciclo() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let h = sondeo(&mut p).await;
    let pausa = h.pause().await;
    let antes = h.latest().unwrap();
    p.sim.control.fail_reads("cbGetTr69Config", true);
    pausa.resume();
    esperar_hasta(PLAZO, "error de las lecturas de 60 s", async || {
        h.slow_error().is_some()
    })
    .await;
    let filas = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM samples_raw")
            .fetch_one(&p.state.db)
            .await
            .unwrap()
    };
    let n = filas().await;
    // Las lecturas de 10 s siguen: hay muestras nuevas (una por segundo como
    // mucho, `ts` es la clave) y el sondeo está sano.
    esperar_hasta(PLAZO, "muestras nuevas", async || filas().await >= n + 2).await;
    assert_eq!(h.error(), None);
    assert_eq!(h.failures(), 0);
    esperar_hasta(PLAZO, "sondeo sano", async || h.healthy()).await;
    let s = h.latest().unwrap();
    assert!(s.slow_error.is_some());
    assert!(s.at > antes.at);
    // Se conservan los datos de 60 s anteriores.
    assert_eq!(s.tr69_activo, Some(true));
    assert_eq!(s.hosts, antes.hosts);
    assert_eq!(s.slow_at, antes.slow_at);

    // Se reintentan en el ciclo siguiente.
    p.sim.control.fail_reads("cbGetTr69Config", false);
    esperar_hasta(PLAZO, "lecturas de 60 s recuperadas", async || {
        h.slow_error().is_none() && h.latest().unwrap().slow_at > antes.slow_at
    })
    .await;
}

#[tokio::test]
async fn sigue_sano_durante_una_pausa() {
    let mut p = PanelPrueba::nuevo().arrancar().await;
    let fast = Duration::from_millis(500);
    let h = sondeo_con(&mut p, PollerConfig { fast, ..config() }).await;
    let pausa = h.pause().await;
    // Más de 3 intervalos sin datos nuevos.
    tokio::time::sleep(fast * 3 + Duration::from_millis(50)).await;
    assert!(h.healthy());
    pausa.resume();
    assert!(h.healthy(), "deja de estar sano justo al reanudar");
}

#[tokio::test]
async fn despertar_lee_sin_esperar_al_intervalo() {
    let p = PanelPrueba::nuevo().sin_router().arrancar().await;
    let h = Poller::spawn_with(
        p.state.clone(),
        PollerConfig {
            fast: Duration::from_secs(60),
            ..config()
        },
    );
    esperar_hasta(PLAZO, "primer ciclo sin router", async || {
        h.sin_configurar()
    })
    .await;
    let mut cfg = hgu::ClientConfig::new(&p.sim.base_url, crate::comun::USER, crate::comun::PASS);
    cfg.min_gap = Duration::from_millis(1);
    p.state.hgu.reconfigurar(cfg).await;
    h.despertar();
    esperar_hasta(PLAZO, "lectura tras despertar", async || {
        h.latest().is_some()
    })
    .await;
}
