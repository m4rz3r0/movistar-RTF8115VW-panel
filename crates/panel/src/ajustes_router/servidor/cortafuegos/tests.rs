//! Pruebas del cortafuegos de la tarjeta: el ping por versión, lo
//! pendiente (solo lo abierto a cualquiera) y la regla del panel.

use super::*;

fn filtros() -> Vec<Filtro> {
    cf::analizar(include_str!(
        "../../../../../hgu/fixtures/paginas/scbidirectionalflt_ls.asp"
    ))
    .unwrap()
}

/// La regla del panel en el filtro IPv4 de la copia saneada.
fn con_regla(mut f: Vec<Filtro>) -> Vec<Filtro> {
    let mut r = f[0].reglas[8].clone();
    (r.rid, r.action, r.icmp_type) = ("16".into(), "0".into(), "25".into());
    f[0].reglas.push(r);
    f
}

#[test]
fn el_ping_por_version() {
    let f = filtros();
    let p = ping(&f);
    assert_eq!((p.v4, p.v6, p.regla), (true, true, false));
    assert_eq!(estado(p).1, "ajustes-estado-cortafuegos-ping");
    // Con la regla, la del operador sigue dejando pasar el ping de IPv4
    // (la del panel va detrás): la tarjeta nunca dice que no responde, y el
    // motivo y lo pendiente dicen que la regla está puesta pero no basta.
    let con = con_regla(f.clone());
    let p = ping(&con);
    assert_eq!((p.v4, p.v6, p.regla), (true, true, true));
    assert_eq!(estado(p).1, "ajustes-estado-cortafuegos-ping");
    assert!(motivo_regla(&con).unwrap().contains("sigue respondiendo"));
    let mut sin_v6 = con_regla(f.clone());
    sin_v6[1].reglas.retain(|r| r.icmp_type != "55");
    let p = ping(&sin_v6);
    assert_eq!((p.v4, p.v6, p.regla), (true, false, true));
    assert_eq!(estado(p).1, "ajustes-estado-cortafuegos-ping-ipv4");
    // Sin ninguna otra regla que abra el ping, solo «regla puesta», sin
    // afirmar su efecto.
    let mut solo_regla = con_regla(f);
    solo_regla[1].reglas.retain(|r| r.icmp_type != "55");
    solo_regla[0].reglas.remove(8);
    let p = ping(&solo_regla);
    assert_eq!((p.v4, p.v6, p.regla), (false, false, true));
    assert_eq!(estado(p).1, "ajustes-estado-cortafuegos-regla-puesta");
}

/// Una regla con la huella pero desactivada no cuenta para el estado
/// (el ping de IPv4 sigue abierto), aunque sí impide otra alta.
#[test]
fn la_regla_desactivada_no_cuenta() {
    let mut f = con_regla(filtros());
    f[0].reglas.last_mut().unwrap().enable = "0".into();
    let p = ping(&f);
    assert_eq!((p.v4, p.regla), (true, false));
    assert!(hay_regla(&f));
}

/// Sin «sin ping» en este router, la recomendación no ofrece la regla del
/// panel: lo pendiente, ping incluido, es pedir al operador que lo cierre.
#[test]
fn sin_la_funcion_no_ofrece_la_regla() {
    let f = filtros();
    let p = ping(&f);
    assert!(p.v4);
    let t = texto(&f, p, &problema(&f, p), false);
    assert!(!t.contains("pase más desapercibido"), "{t}");
    assert!(t.contains("operador"), "{t}");
    let mut f = con_regla(filtros());
    f[0].reglas.last_mut().unwrap().enable = "0".into();
    f[1].reglas.retain(|r| r.icmp_type != "55");
    let p = ping(&f);
    let t = texto(&f, p, &problema(&f, p), false);
    assert!(!t.contains("desactivada"), "{t}");
    assert!(t.contains("operador"), "{t}");
}
