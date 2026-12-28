//! El catálogo de ajustes se comprueba al arrancar.

/// Un catálogo de ajustes que no cuadra con el de funciones no deja
/// arrancar el panel, y cada fallo se dice.
#[test]
fn catalogo_roto_no_arranca() {
    let roto = ajustes::CatalogoAjustes::from_toml(
        &[(
            "wifi",
            r#"
[[ajuste]]
id = "wifi.prueba"
tema = "wifi"
nivel = "basico"
leer = { funcion = "cbNoExiste" }
"#,
        )],
        "",
    )
    .unwrap();
    let f = catalogo::Catalogo::load().unwrap();
    let m = catalogo::mask::Mascara::load().unwrap();
    let e = panel::state::comprobar_ajustes(roto, &f, &m).unwrap_err();
    assert!(e.contains("wifi.prueba"), "{e}");
    let real = ajustes::CatalogoAjustes::load().unwrap();
    assert!(panel::state::comprobar_ajustes(real, &f, &m).is_ok());
}
