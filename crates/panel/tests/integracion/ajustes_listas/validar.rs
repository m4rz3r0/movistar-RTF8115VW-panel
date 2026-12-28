//! Validación de las reservas DHCP, sin servidor: IP, MAC y difusión.

use super::*;

/// Una reserva nueva en la red de fábrica, contra las dos que ya hay (.68
/// y .69). La MAC se compara sin mirar mayúsculas ni el separador.
#[test]
fn reserva_nueva() {
    use ErrorReserva::*;
    let e = existentes();
    let libre = "02:00:00:00:00:03";
    for (mac, otra, esperado) in [
        (libre, "192.168.1.62", Ok(())),
        (libre, "192.0.2.10", Err(FueraDeLaRed)),
        (libre, "198.51.100.62", Err(FueraDeLaRed)),
        (libre, "203.0.113.1", Err(FueraDeLaRed)),
        (libre, "192.168.1.1", Err(IpDelRouter)),
        (libre, "192.168.1.69", Err(IpRepetida)),
        ("02:00:00:00:00:04", "192.168.1.90", Err(MacRepetida)),
        ("02-00-00-00-00-04", "192.168.1.90", Err(MacRepetida)),
        (" 02-00-00-00-00-04 ", "192.168.1.90", Err(MacRepetida)),
    ] {
        let r = validar_reserva(mac, ip(otra), LAN, &e, None);
        assert_eq!(r, esperado, "{mac} {otra}");
    }
    let mut mayusculas = existentes();
    mayusculas[0].1 = "02:00:00:00:00:0A".into();
    let r = validar_reserva(
        "02:00:00:00:00:0a",
        ip("192.168.1.90"),
        LAN,
        &mayusculas,
        None,
    );
    assert_eq!(r, Err(MacRepetida));
}

/// La primera y la última dirección de la red son de toda la red (en una
/// red de documentación, 192.0.2.0/24).
#[test]
fn difusion() {
    let lan = (Ipv4Addr::new(192, 0, 2, 1), Ipv4Addr::new(255, 255, 255, 0));
    for (otra, esperado) in [
        ("192.0.2.255", Err(ErrorReserva::Difusion)),
        ("192.0.2.0", Err(ErrorReserva::Difusion)),
        ("192.0.2.254", Ok(())),
    ] {
        let r = validar_reserva("02:00:00:00:00:03", ip(otra), lan, &[], None);
        assert_eq!(r, esperado, "{otra}");
    }
}

/// Al editar la reserva 0, su propia MAC e IP no cuentan como repetidas;
/// las de la 1, sí.
#[test]
fn editar_la_misma_no_es_repetida() {
    let e = existentes();
    for (mac, otra, esperado) in [
        ("02:00:00:00:00:04", "192.168.1.68", Ok(())),
        ("02:00:00:00:00:04", "192.168.1.70", Ok(())),
        (
            "02:00:00:00:00:04",
            "192.168.1.69",
            Err(ErrorReserva::IpRepetida),
        ),
        (
            "02:00:00:00:00:01",
            "192.168.1.68",
            Err(ErrorReserva::MacRepetida),
        ),
    ] {
        let r = validar_reserva(mac, ip(otra), LAN, &e, Some("0"));
        assert_eq!(r, esperado, "{mac} {otra}");
    }
}
