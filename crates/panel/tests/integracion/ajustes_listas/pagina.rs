//! Páginas de Red local y Puertos: cuándo se ofrece fijar una IP y el aviso de
//! una regla sin destino.

use super::*;

/// Ids de las filas de la lista cuyo título es el texto de `clave`
/// (`id="fila-…"`).
fn filas(html: &str, clave: &str) -> Vec<String> {
    let titulo = es(clave);
    let desde = html
        .find(&format!(">{titulo}</h2>"))
        .unwrap_or_else(|| panic!("sin la lista {titulo}"));
    let lista = &html[desde..];
    let lista = lista.split("</section>").next().unwrap();
    lista
        .split(r#"id="fila-"#)
        .skip(1)
        .map(|f| f.split('"').next().unwrap().to_owned())
        .collect()
}

/// El detalle abierto en la página (lo que hay dentro de su `<section>`).
fn detalle(html: &str) -> &str {
    html.split(r#"class="detalle detalle-lateral""#)
        .nth(1)
        .unwrap_or_else(|| panic!("sin detalle: {html}"))
        .split("</section>")
        .next()
        .unwrap()
}

/// «Fijar esta IP» de un dispositivo, con su IP y su nombre.
fn fijar_de(ip: &str, equipo: &str) -> String {
    es_con(
        "ajuste-red_local-dispositivos-fijar-de",
        &[("ip", ip.into()), ("equipo", equipo.into())],
    )
}

/// Los detalles de todos los dispositivos de Red local, uno por fila.
async fn detalles_de_dispositivos(p: &Panel, cookie: &str) -> Vec<String> {
    let html = pagina(p, cookie, "/settings/local-network").await;
    let mut out = Vec::new();
    for id in filas(&html, "ajuste-red_local-dispositivos-titulo") {
        let html = pagina(p, cookie, &format!("/settings/local-network/{id}")).await;
        out.push(detalle(&html).to_owned());
    }
    out
}

/// Sin «Fijar esta IP» donde el servidor la rechazaría siempre (una IP de
/// otra red, la de otra reserva) ni para un dispositivo desconectado (su última
/// IP puede tenerla ya otro): una nota breve en su lugar.
#[tokio::test]
async fn sin_fijar_si_no_se_puede() {
    let (p, cookie) = PanelPrueba::nuevo()
        .capa(&variante("dispositivos-irregulares"))
        .arrancar_con_gestor()
        .await;
    // Otra reserva con la IP de host-2.
    p.state
        .hgu
        .write(
            "dhcp.asp",
            "cbDhcpV4SvrPoolSetStatic",
            &[
                ("rtm_cfg_dhcpv4_svr_pool_id", "0"),
                ("rtm_dhcpv4_svr_pool_static_id", "-1"),
                ("mac_addr", "02:00:00:00:00:0b"),
                ("ipv4_addr", "192.168.1.62"),
                ("adm_state", "1"),
            ],
        )
        .await
        .unwrap();
    let detalles = detalles_de_dispositivos(&p, &cookie).await.join("\n");
    // «Fijar esta IP: <ip>», sin el nombre del dispositivo que va detrás.
    let fijar = es_hasta("ajuste-red_local-dispositivos-fijar-de", "ip");
    for ip in ["198.51.100.76", "192.168.1.61", "192.168.1.62"] {
        let fijar_ip = format!("{fijar}{ip} ");
        assert!(!detalles.contains(&fijar_ip), "{ip}: {detalles}");
    }
    assert!(detalles.contains(&fijar_de("192.168.1.64", "host-4")));
    let no_fijable = es("ajuste-red_local-dispositivos-no-fijable");
    assert_eq!(detalles.matches(&no_fijable).count(), 2);
    let desconectado = es("ajuste-red_local-dispositivos-fijar-desconectado");
    assert_eq!(detalles.matches(&desconectado).count(), 1);
}

/// La regla de las fixtures va a 192.168.1.75, que no es de ningún
/// dispositivo ni de ninguna IP fija: la página lo avisa.
#[tokio::test]
async fn aviso_destino_inexistente_en_la_pagina() {
    let p = PanelPrueba::nuevo().arrancar().await;
    let cookie = sesion(&p).await;
    let html = pagina(&p, &cookie, "/settings/ports").await;
    assert!(!html.contains(&es("ajustes-hueco")), "{html}");
    assert!(html.contains(&es("ajuste-puertos-reglas-abrir")), "{html}");
    let ids = filas(&html, "ajuste-puertos-reglas-titulo");
    assert_eq!(ids.len(), 1, "{html}");
    let fila = html
        .split(&format!(r#"id="fila-{}""#, ids[0]))
        .nth(1)
        .unwrap()
        .split("</tr>")
        .next()
        .unwrap();
    let sin_destino = es("ajuste-puertos-reglas-estado-sin-destino");
    assert!(fila.contains(&sin_destino), "{fila}");
    // Su detalle dice qué hacer.
    let html = pagina(&p, &cookie, &format!("/settings/ports/{}", ids[0])).await;
    let que_hacer = es("ajuste-puertos-reglas-destino-perdido-desc");
    assert!(detalle(&html).contains(&que_hacer), "{html}");
}
