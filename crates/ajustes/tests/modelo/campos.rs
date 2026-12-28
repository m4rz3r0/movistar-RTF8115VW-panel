//! Campos: solo lectura, dependencias y secretos tapados.

use super::*;

#[test]
fn campos_de_solo_lectura() {
    // Sin `escribe`, con su motivo: vale y no cuenta para el riesgo.
    let solo = "[[ajuste]]\nid = \"wifi.estado\"\ntema = \"wifi\"\nnivel = \"basico\"\n\
        leer = { funcion = \"cbGetX\" }\n\n[[ajuste.campo]]\nid = \"nombre\"\nlee = \"nombre\"\n\
        tipo = \"texto\"\nsolo_lectura = \"ajustes-solo-lectura-estado\"\n";
    let f = fallos(solo, "");
    assert!(f.is_empty(), "{f:#?}");
    let c = cargar(&[("wifi", solo)], "");
    let a = c.ajuste("wifi.estado").unwrap();
    assert!(a.campos[0].escribe.is_none());
    assert!(a.campos[0].escribible().is_none());
    assert_eq!(riesgo(a, &funciones()), Riesgo::Bajo);
    assert!(claves_requeridas(a).contains(&"ajustes-solo-lectura-estado".to_owned()));

    // Sin `escribe` ni `solo_lectura`.
    let sin_nada = solo.replace("solo_lectura = \"ajustes-solo-lectura-estado\"\n", "");
    falla_con(
        &fallos(&sin_nada, ""),
        "wifi.estado.nombre",
        "sin `escribe`, el campo necesita `solo_lectura`",
    );
    // `solo_lectura` en un campo que se puede escribir.
    let con_escribe = WIFI.replace(
        "lee = \"nombre\"\ntipo = \"texto\"",
        "lee = \"nombre\"\ntipo = \"texto\"\nsolo_lectura = \"ajustes-solo-lectura-estado\"",
    );
    falla_con(
        &fallos(&con_escribe, ""),
        "wifi.red.nombre",
        "`solo_lectura` con `escribe`",
    );
}

/// `requiere`: al poner un campo en un valor, otro del mismo ajuste tiene que
/// venir también (la toma del espejo al encenderlo). `comprobar` exige que el
/// otro campo exista, no sea el mismo y que el valor sea válido.
#[test]
fn requiere_otro_campo_del_mismo_ajuste() {
    let con = |requiere: &str| {
        WIFI.replace(
            "invertido = true\nrecomendado = \"true\"",
            &format!("invertido = true\nrecomendado = \"true\"\nrequiere = {requiere}"),
        )
    };
    let bien = con(r#"{ campo = "seguridad", cuando = "true" }"#);
    let f = fallos(&bien, "");
    assert!(f.is_empty(), "{f:#?}");
    let c = cargar(&[("wifi", &bien)], "");
    let r = c.ajuste("wifi.red").unwrap().campo("visible").unwrap();
    let r = r.requiere.as_ref().expect("requiere cargado");
    assert_eq!((r.campo.as_str(), r.cuando.as_str()), ("seguridad", "true"));

    falla_con(
        &fallos(&con(r#"{ campo = "no_existe", cuando = "true" }"#), ""),
        "wifi.red.visible",
        "requiere",
    );
    falla_con(
        &fallos(&con(r#"{ campo = "visible", cuando = "true" }"#), ""),
        "wifi.red.visible",
        "requiere",
    );
    falla_con(
        &fallos(&con(r#"{ campo = "seguridad", cuando = "quizá" }"#), ""),
        "wifi.red.visible",
        "requiere",
    );
    // El campo exigido tiene que poder escribirse.
    falla_con(
        &fallos(&con(r#"{ campo = "clave_basica", cuando = "true" }"#), ""),
        "wifi.red.visible",
        "requiere",
    );
}

/// Límites de la excepción de la regla 8: solo un secreto de la web básica
/// con `solo_lectura` conserva su `escribe`. Un texto de la web básica o un
/// secreto de la web avanzada con `solo_lectura` y `escribe` siguen siendo
/// un error del catálogo.
#[test]
fn excepcion_de_solo_lectura_con_escribe_solo_para_secretos_basicos() {
    let f = fallos(WIFI, "");
    assert!(f.is_empty(), "el secreto básico de WIFI vale: {f:#?}");
    let texto_basico = format!(
        "{WIFI}\n[[ajuste.campo]]\nid = \"nombre_basico\"\n\
         escribe = {{ funcion = \"te_x.wl\", parametro = \"wlSsid\" }}\nlee = \"nombre\"\n\
         tipo = \"texto\"\nsolo_lectura = \"ajustes-solo-lectura-basica\"\n"
    );
    falla_con(
        &fallos(&texto_basico, ""),
        "wifi.avanzado.nombre_basico",
        "`solo_lectura` con `escribe`",
    );
    let secreto_avanzado = WIFI.replace(
        "lee = \"key_phrase\"\ntipo = \"secreto\"\nvalidar = { min = 8, max = 63 }",
        "lee = \"key_phrase\"\ntipo = \"secreto\"\nvalidar = { min = 8, max = 63 }\n\
         solo_lectura = \"ajustes-solo-lectura-basica\"",
    );
    assert_ne!(secreto_avanzado, WIFI, "el reemplazo tiene que casar");
    falla_con(
        &fallos(&secreto_avanzado, ""),
        "wifi.red.clave",
        "`solo_lectura` con `escribe`",
    );
}

/// Un secreto que el router da tapado al leer tiene que poder pedirse: un
/// ajuste que escribe su función necesita un campo `secreto` editable para
/// él.
#[test]
fn secreto_tapado_necesita_su_campo() {
    let marcadas = FUNCIONES.replace(
        "nombre = \"key_phrase\"\netiqueta = \"Clave\"\ntipo = \"secret\"",
        "nombre = \"key_phrase\"\netiqueta = \"Clave\"\ntipo = \"secret\"\ntapado = true",
    );
    assert_ne!(marcadas, FUNCIONES, "el reemplazo tiene que casar");
    let f = Catalogo::from_toml(&marcadas).unwrap();
    let con = comprobar(&cargar(&[("wifi", WIFI)], ""), &f, &mascara());
    // wifi.red tiene su campo; wifi.avanzado escribe cbSetX sin él.
    assert!(!con.iter().any(|x| x.starts_with("wifi.red:")), "{con:#?}");
    falla_con(&con, "wifi.avanzado", "tapado");
    // Sin el campo, también wifi.red.
    let sin = WIFI.replace(
        "[[ajuste.campo]]\nid = \"clave\"\nescribe = { funcion = \"cbSetX\", parametro = \"key_phrase\" }\n\
         lee = \"key_phrase\"\ntipo = \"secreto\"\nvalidar = { min = 8, max = 63 }\n",
        "",
    );
    assert_ne!(sin, WIFI, "el reemplazo tiene que casar");
    let fallos = comprobar(&cargar(&[("wifi", &sin)], ""), &f, &mascara());
    falla_con(&fallos, "wifi.red:", "tapado");
}
