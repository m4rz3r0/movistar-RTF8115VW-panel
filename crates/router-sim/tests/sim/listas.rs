//! Listas: la posición no es el id de la instancia.

use super::*;

const NAT: &str = "rtm_cfg_nat_port_mapping";

/// Crea una redirección con ese `desc` (sin id) y devuelve el id asignado.
async fn crear_nat(c: &Client, desc: &str) -> String {
    c.write("natportmap.asp", "cbSetNatPortMapping", &[("desc", desc)])
        .await
        .unwrap();
    let todas = c
        .call("cbGetNatPortMapping", &[("all", "ALL")])
        .await
        .unwrap();
    todas
        .all(NAT)
        .into_iter()
        .find(|e| e.text_of("desc") == Some(desc))
        .and_then(|e| e.text_of("nat_port_mapping_id"))
        .unwrap()
        .to_owned()
}

/// `…_0i` es la posición en la lista, como en el router real: al borrar
/// una del medio, las de detrás se adelantan, y la posición ya no es el id.
#[tokio::test]
async fn lectura_por_0i_es_la_posicion_tras_borrar_en_medio() {
    let sim = start().await;
    let c = client(&sim, Duration::from_secs(5));
    let leer = |posicion: &'static str| {
        let c = c.clone();
        async move {
            c.call("cbGetNatPortMapping", &[("nat_port_mapping_0i", posicion)])
                .await
        }
    };
    let primera = crear_nat(&c, "primera").await;
    let segunda = crear_nat(&c, "segunda").await;
    let tercera = crear_nat(&c, "tercera").await;
    let mut ids = [primera.clone(), segunda.clone(), tercera.clone()];
    ids.sort();
    assert_eq!(ids.len(), 3);
    // Borra la del medio y edita la tercera.
    c.write(
        "natportmap.asp",
        "cbSetNatPortMapping",
        &[("nat_port_mapping_id", &segunda), ("del", "DEL")],
    )
    .await
    .unwrap();
    c.write(
        "natportmap.asp",
        "cbSetNatPortMapping",
        &[
            ("nat_port_mapping_id", &tercera),
            ("desc", "tercera-editada"),
        ],
    )
    .await
    .unwrap();
    // Detrás de la de las fixtures (posición 0) van la primera y la tercera.
    let n = leer("1").await.unwrap();
    assert_eq!(campo_de(&n, NAT, "desc").as_deref(), Some("primera"));
    assert_eq!(
        campo_de(&n, NAT, "nat_port_mapping_0i").as_deref(),
        Some("1")
    );
    let n = leer("2").await.unwrap();
    assert_eq!(
        campo_de(&n, NAT, "nat_port_mapping_id"),
        Some(tercera.clone())
    );
    assert_eq!(
        campo_de(&n, NAT, "desc").as_deref(),
        Some("tercera-editada")
    );
    assert!(leer("3").await.is_err(), "no hay cuarta posición");
    // El 0i de la instancia de las fixtures no cambia; el de las nuevas es su id.
    let todas = c
        .call("cbGetNatPortMapping", &[("all", "ALL")])
        .await
        .unwrap();
    let indices: Vec<(String, String)> = todas
        .all(NAT)
        .into_iter()
        .map(|e| {
            (
                e.text_of("nat_port_mapping_id").unwrap().to_owned(),
                e.text_of("nat_port_mapping_0i").unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        indices,
        vec![
            ("0".into(), "0".into()),
            (primera.clone(), primera),
            (tercera.clone(), tercera)
        ]
    );
}
