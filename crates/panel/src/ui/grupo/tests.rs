//! Tests del diálogo de grupo: resumen, pasos con sus casillas y pestañas, y valores legibles.

use super::*;
use crate::ajustes_router::PasoVista;

fn grupo(pasos: Vec<PasoVista>) -> GrupoVista {
    GrupoVista {
        token: "t".into(),
        titulo: "ajuste-wifi-red_24-titulo".into(),
        pasos,
        riesgo: RiesgoCambio::Medio,
        efecto: Some("efecto-wifi_red".into()),
        vigilancia_s: 120,
        detalle: None,
        aviso: None,
        borra: false,
        proveedor_dns: None,
    }
}

#[test]
fn desmarcados_solo_los_pasos_con_cambios() {
    let paso = |indice, sin_cambios| PasoVista {
        indice,
        sin_cambios,
        campos: vec![],
        titulo: None,
        nota: None,
        ..Default::default()
    };
    let pasos = vec![paso(0, false), paso(1, true), paso(2, false)];
    assert_eq!(desmarcados(&pasos, &[true, false, false]), vec![2]);
    assert_eq!(
        desmarcados(&pasos, &[true, false, true]),
        Vec::<usize>::new()
    );
    assert_eq!(marcados_de(&grupo(pasos)), vec![true, false, true]);
}

#[test]
fn marcados_iniciales_respetan_desmarcado() {
    let paso = |indice, sin_cambios, desmarcado| PasoVista {
        indice,
        sin_cambios,
        desmarcado,
        ..Default::default()
    };
    let g = grupo(vec![
        paso(0, false, false),
        paso(1, false, true),
        paso(2, true, false),
    ]);
    assert_eq!(marcados_de(&g), vec![true, false, false]);
}

/// Al cambiar de proveedor, el grupo nuevo conserva lo que se había
/// tocado, paso a paso por su clave, aunque cambie de posición.
#[test]
fn marcas_se_conservan_por_clave() {
    let paso = |indice, clave: &str, desmarcado| PasoVista {
        indice,
        clave: Some(clave.into()),
        desmarcado,
        ..Default::default()
    };
    let viejo = grupo(vec![
        paso(0, "dns_casa", false),
        paso(1, "aviso_operador", false),
        paso(2, "hora_neutra", true),
    ]);
    // El aviso, desmarcado a mano; la hora, marcada a mano.
    let marcas = [true, false, true];
    let mut nuevo = grupo(vec![
        paso(0, "aviso_operador", false),
        paso(1, "gestion_remota", false),
        paso(2, "dns_casa", false),
        paso(3, "hora_neutra", true),
    ]);
    assert_eq!(
        marcas_conservadas(&viejo, &marcas, &nuevo),
        vec![false, true, true, true]
    );
    // Lo que ya no cambia nada, desmarcado.
    nuevo.pasos[2].sin_cambios = true;
    assert_eq!(
        marcas_conservadas(&viejo, &marcas, &nuevo),
        vec![false, true, false, true]
    );
}
