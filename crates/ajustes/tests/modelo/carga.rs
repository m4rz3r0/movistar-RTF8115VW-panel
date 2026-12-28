//! Carga del catálogo de ajustes: TOML roto.

use super::*;

#[test]
fn campos_desconocidos_o_toml_roto_no_cargan() {
    let raro = WIFI.replace(
        "nivel = \"avanzado\"",
        "nivel = \"avanzado\"\ncolor = \"rojo\"",
    );
    let e = CatalogoAjustes::from_toml(&[("wifi", &raro)], "").unwrap_err();
    assert!(e.to_string().contains("wifi"), "{e}");
    assert!(CatalogoAjustes::from_toml(&[("wifi", "[[ajuste]")], "").is_err());
    assert!(CatalogoAjustes::from_toml(&[], "[[excluida]]\nfuncion = \"x\"").is_err());
}
