//! Validación de un valor legible sin el catálogo (la que usa también la
//! página en el navegador): las mismas reglas y límites que `a_router`.

use ajustes::{ErrorValor, Limites, TipoCampo, validar_legible};

fn validar(tipo: TipoCampo, l: Limites, v: &str) -> Result<(), ErrorValor> {
    validar_legible(tipo, l, |k| ["wpa2", "abierta"].contains(&k), v)
}

const SIN: Limites = Limites {
    min: None,
    max: None,
    ascii: false,
    opcional: false,
};

#[test]
fn numeros_ip_mac_opciones_y_si_no() {
    let l = Limites {
        min: Some(1),
        max: Some(64),
        ..SIN
    };
    assert_eq!(validar(TipoCampo::Numero, l, "64"), Ok(()));
    let rango = Err(ErrorValor::FueraDeRango {
        min: Some(1),
        max: Some(64),
    });
    assert_eq!(validar(TipoCampo::Numero, l, "65"), rango);
    assert_eq!(validar(TipoCampo::Numero, l, "1.5"), rango);
    assert_eq!(
        validar(TipoCampo::Ip, SIN, "192.0.2.300"),
        Err(ErrorValor::Ip)
    );
    assert_eq!(validar(TipoCampo::Ip, SIN, " 192.0.2.30 "), Ok(()));
    assert_eq!(validar(TipoCampo::Mac, SIN, "02-00-00-00-00-0A"), Ok(()));
    assert_eq!(
        validar(TipoCampo::Mac, SIN, "02:00:00:00:00"),
        Err(ErrorValor::Mac)
    );
    assert_eq!(validar(TipoCampo::Opcion, SIN, "wpa2"), Ok(()));
    assert_eq!(
        validar(TipoCampo::Opcion, SIN, "wep"),
        Err(ErrorValor::Opcion)
    );
    assert_eq!(validar(TipoCampo::Booleano, SIN, "true"), Ok(()));
    assert_eq!(
        validar(TipoCampo::Booleano, SIN, "sí"),
        Err(ErrorValor::Opcion)
    );
}
