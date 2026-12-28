//! Validación de las reglas de puertos, sin servidor: rangos y solapes.

use super::*;

fn regla(id: Option<&str>, protocolo: Protocolo, externo: (u16, u16)) -> ReglaPuertos {
    ReglaPuertos {
        id: id.map(str::to_owned),
        nombre: "Consola".into(),
        protocolo,
        externo,
        interno: externo,
        ip: ip("192.168.1.62"),
        activa: true,
    }
}

/// `regla` con otros puertos internos.
fn con_interno(mut r: ReglaPuertos, interno: (u16, u16)) -> ReglaPuertos {
    r.interno = interno;
    r
}

/// `regla` hacia otra IP.
fn hacia(mut r: ReglaPuertos, destino: &str) -> ReglaPuertos {
    r.ip = ip(destino);
    r
}

/// Una regla sola, sin otras con las que chocar: puertos, rangos y destino.
#[test]
fn regla_sin_otras() {
    use ErrorRegla::*;
    let tcp = |externo| regla(None, Protocolo::Tcp, externo);
    for (r, esperado) in [
        (tcp((0, 10)), Err(PuertoCero)),
        (con_interno(tcp((10, 10)), (0, 0)), Err(PuertoCero)),
        (tcp((9010, 9000)), Err(RangoInvertido)),
        (
            con_interno(tcp((9000, 9000)), (90, 80)),
            Err(RangoInvertido),
        ),
        (
            con_interno(tcp((9000, 9010)), (9000, 9005)),
            Err(RangosDistintos),
        ),
        // Otro puerto interno del mismo tamaño.
        (con_interno(tcp((9000, 9001)), (80, 81)), Ok(())),
        (hacia(tcp((9000, 9000)), "192.0.2.10"), Err(FueraDeLaRed)),
        (hacia(tcp((9000, 9000)), "192.168.1.1"), Err(FueraDeLaRed)),
        (hacia(tcp((9000, 9000)), "192.168.1.0"), Err(FueraDeLaRed)),
    ] {
        assert_eq!(validar_regla(&r, &[], LAN), esperado, "{r:?}");
    }
    // La última dirección es de toda la red (en una red de documentación).
    let doc = (Ipv4Addr::new(192, 0, 2, 1), Ipv4Addr::new(255, 255, 255, 0));
    for (destino, esperado) in [("192.0.2.255", Err(FueraDeLaRed)), ("192.0.2.254", Ok(()))] {
        let r = hacia(tcp((9000, 9000)), destino);
        assert_eq!(validar_regla(&r, &[], doc), esperado, "{destino}");
    }
}

/// Contra las reglas del router de las pruebas (8080 TCP y 3074–3075 UDP):
/// choca la que abre un puerto suyo con el mismo protocolo.
#[test]
fn solapes() {
    let e = vec![
        regla(Some("0"), Protocolo::Tcp, (8080, 8080)),
        regla(Some("1"), Protocolo::Udp, (3074, 3075)),
    ];
    let solapa = Err(ErrorRegla::Solapa);
    for (r, esperado) in [
        (regla(None, Protocolo::Tcp, (9000, 9000)), Ok(())),
        (regla(None, Protocolo::Udp, (8080, 8080)), Ok(())),
        (regla(None, Protocolo::Tcp, (3074, 3075)), Ok(())),
        (regla(None, Protocolo::Ambos, (9000, 9010)), Ok(())),
        (regla(None, Protocolo::Tcp, (8080, 8080)), solapa),
        (regla(None, Protocolo::Tcp, (8000, 8080)), solapa),
        (regla(None, Protocolo::Udp, (3075, 3080)), solapa),
        (regla(None, Protocolo::Ambos, (8080, 8080)), solapa),
        (regla(None, Protocolo::Ambos, (3070, 3074)), solapa),
        // Editar la 1 con los puertos de la 0.
        (regla(Some("1"), Protocolo::Tcp, (8080, 8080)), solapa),
        // Editar la 0 sin cambiar sus puertos no choca consigo misma.
        (regla(Some("0"), Protocolo::Tcp, (8080, 8080)), Ok(())),
    ] {
        assert_eq!(validar_regla(&r, &e, LAN), esperado, "{r:?}");
    }
}
