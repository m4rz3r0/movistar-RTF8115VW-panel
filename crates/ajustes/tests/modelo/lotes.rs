//! Lotes de mejoras: lo que un paso no puede escribir y elecciones a medias.

use super::*;

/// Una red WiFi principal con los dos ajustes de [`WIFI`] y una acción.
const RED: &str = r#"
[[elemento]]
id = "red-1"
tema = "wifi"
ajustes = ["wifi.red", "wifi.avanzado"]
papel = "principal"

[[accion]]
id = "ocultar_nombre"
tema = "wifi"
campo = "visible"
valor = "false"
"#;

/// Lotes válidos contra [`WIFI`] y [`RED`]: una acción por red, un campo con
/// condición, un campo por red opcional y una elección.
const LOTES: &str = r#"
[[paso]]
respaldo = "criterio"
id = "ocultar"
tema = "wifi"
accion = "ocultar_nombre"
para_cada = "red_wifi"

[[paso]]
respaldo = "criterio"
id = "maximo"
tema = "wifi"
campo = "wifi.avanzado.maximo"
valor = "8"
si = { campo = "wifi.red.visible", valor = "true" }

[[paso]]
respaldo = "criterio"
id = "seguro"
tema = "wifi"
campo = "seguridad"
valor = "wpa2"
para_cada = "red_wifi"
opcional = true

[[paso]]
respaldo = "criterio"
id = "elegido"
tema = "wifi"
ajuste = "wifi.avanzado"
elegir = "tope"

[[eleccion]]
id = "tope"

[[eleccion.opcion]]
id = "poco"
defecto = true
respaldo = "criterio"
valores = { maximo = "4" }

[[eleccion.opcion]]
id = "mucho"
valores = { maximo = "32" }

[[lote]]
id = "prueba"
icono = "escudo"
pasos = ["ocultar", "maximo", "seguro", "elegido"]
avisos = ["uno"]
consejos = ["dos"]
"#;

fn con(lotes: &str) -> CatalogoAjustes {
    cargar(&[("wifi", &format!("{WIFI}\n{RED}"))], "")
        .con_lotes(lotes)
        .expect("lotes sintéticos legibles")
}

fn fallos_de(lotes: &str) -> Vec<String> {
    comprobar(&con(lotes), &funciones(), &mascara())
}

/// `LOTES` con `de` cambiado por `a` (que tiene que estar).
fn cambiado(de: &str, a: &str) -> String {
    assert!(LOTES.contains(de), "{de}");
    LOTES.replacen(de, a, 1)
}

#[test]
fn paso_sobre_campo_no_escribible_o_secreto_es_error() {
    let solo_lectura = cambiado(
        "campo = \"wifi.avanzado.maximo\"\nvalor = \"8\"",
        "campo = \"wifi.red.clave_basica\"\nvalor = \"clave-de-prueba-1\"",
    );
    falla_con(
        &fallos_de(&solo_lectura),
        "paso maximo",
        "wifi.red.clave_basica no se puede escribir",
    );
    let secreto = cambiado(
        "campo = \"wifi.avanzado.maximo\"\nvalor = \"8\"",
        "campo = \"wifi.red.clave\"\nvalor = \"clave-de-prueba-1\"",
    );
    falla_con(
        &fallos_de(&secreto),
        "paso maximo",
        "wifi.red.clave es un secreto",
    );
}

/// Si una opción no diera valor a un campo que dan las otras, al aplicarla
/// ese campo se quedaría sin valor.
#[test]
fn eleccion_con_opciones_de_campos_distintos_es_error() {
    let mal = cambiado(
        "valores = { maximo = \"32\" }",
        "valores = { maximo = \"32\", otro = \"1\" }",
    );
    falla_con(
        &fallos_de(&mal),
        "elección tope",
        "la opción mucho no da valor a los mismos campos que poco",
    );
}
