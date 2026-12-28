//! Elementos y acciones: referencias que no existen.

use super::*;

/// Un elemento con los dos ajustes de [`WIFI`] y una acción válidos.
const ELEMENTOS: &str = r#"
[[elemento]]
id = "red-1"
tema = "wifi"
ajustes = ["wifi.red", "wifi.avanzado"]
papel = "principal"
interruptor = "wifi.red.visible"
datos = ["wifi.red.seguridad", "wifi.red.clave", "derivado:conectados", "wifi.avanzado.maximo"]
estado = "derivado:estado_red"

[[accion]]
id = "ocultar_nombre"
tema = "wifi"
campo = "visible"
valor = "false"
"#;

/// Fallos de [`WIFI`] con `extra` (elementos y acciones) al final.
fn fallos_con(extra: &str) -> Vec<String> {
    fallos(&format!("{WIFI}\n{extra}"), "")
}

#[test]
fn referencias_que_no_existen_son_error() {
    let casos = [
        (
            "\"wifi.avanzado\"]",
            "\"wifi.avanzado\", \"wifi.nada\"]",
            "wifi.nada no existe",
        ),
        (
            "wifi.red.visible\"",
            "wifi.red.nada\"",
            "el campo nada no existe",
        ),
        (
            "\"wifi.red.clave\"",
            "\"wifi.red.nada\"",
            "el campo nada no existe",
        ),
        (
            "derivado:conectados",
            "derivado:nada",
            "el dato derivado nada no existe",
        ),
        (
            "derivado:estado_red",
            "derivado:nada",
            "la regla de estado nada no existe",
        ),
        (
            "derivado:estado_red",
            "wifi.red.visible",
            "derivado:<nombre>",
        ),
    ];
    for (de, a, texto) in casos {
        falla_con(&fallos_con(&ELEMENTOS.replace(de, a)), "red-1", texto);
    }
    // Un campo de un ajuste que no es del elemento.
    let ajeno = ELEMENTOS.replace(
        "ajustes = [\"wifi.red\", \"wifi.avanzado\"]",
        "ajustes = [\"wifi.red\"]",
    );
    falla_con(
        &fallos_con(&ajeno),
        "red-1",
        "wifi.avanzado no es del elemento",
    );
    // Un ajuste de otro tema.
    let otro_tema = ELEMENTOS.replace("tema = \"wifi\"\najustes", "tema = \"puertos\"\najustes");
    falla_con(&fallos_con(&otro_tema), "red-1", "de otro tema");
    // Una acción sobre un campo que no tiene ningún elemento.
    let accion = ELEMENTOS.replace("campo = \"visible\"", "campo = \"nada\"");
    falla_con(&fallos_con(&accion), "ocultar_nombre", "campo nada");
}
