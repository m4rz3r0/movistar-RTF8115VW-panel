//! Reglas de `comprobar`: funciones, secretos, ids de lista y riesgo.

use super::*;

#[test]
fn rechaza_funcion_inexistente_bloqueada_o_lectura() {
    let inexistente = WIFI.replace(
        "{ funcion = \"cbSetX\", parametro = \"max_clientes\" }",
        "{ funcion = \"cbSetNada\", parametro = \"max_clientes\" }",
    );
    falla_con(&fallos(&inexistente, ""), "wifi.avanzado", "cbSetNada");

    let lectura = WIFI.replace(
        "{ funcion = \"cbSetX\", parametro = \"max_clientes\" }",
        "{ funcion = \"cbGetX\", parametro = \"max_clientes\" }",
    );
    falla_con(
        &fallos(&lectura, ""),
        "wifi.avanzado",
        "no es una escritura",
    );

    let leer_escritura = WIFI.replace(
        "leer = { funcion = \"cbGetX\" }",
        "leer = { funcion = \"cbSetX\" }",
    );
    falla_con(
        &fallos(&leer_escritura, ""),
        "wifi.avanzado",
        "no es una lectura",
    );
    let leer_nada = WIFI.replace(
        "leer = { funcion = \"cbGetX\" }",
        "leer = { funcion = \"cbGetNada\" }",
    );
    falla_con(&fallos(&leer_nada, ""), "wifi.avanzado", "cbGetNada");

    let bloqueada = Catalogo::from_toml(&FUNCIONES.replace(
        "descripcion = \"Escribe X\"",
        "descripcion = \"Escribe X\"\nbloqueada = \"motivo de prueba suficiente\"",
    ))
    .unwrap();
    let f = comprobar(&cargar(&[("wifi", WIFI)], ""), &bloqueada, &mascara());
    falla_con(&f, "wifi.avanzado", "bloqueada");
}

#[test]
fn rechaza_secreto_mal_declarado() {
    // Parámetro secreto en un campo de texto.
    let visible = WIFI.replace(
        "lee = \"key_phrase\"\ntipo = \"secreto\"\nvalidar",
        "lee = \"key_phrase\"\ntipo = \"texto\"\nvalidar",
    );
    falla_con(
        &fallos(&visible, ""),
        "wifi.red.clave",
        "el parámetro key_phrase es secreto y el campo no es `secreto`",
    );
    // Parámetro `text` que la máscara reconoce como secreto.
    let por_mascara = WIFI.replace("parametro = \"nombre\"", "parametro = \"wlPassphrase\"");
    falla_con(
        &fallos(&por_mascara, ""),
        "wifi.red.nombre",
        "el parámetro wlPassphrase es secreto y el campo no es `secreto`",
    );
    // Un parámetro corriente que se lee de un elemento secreto: el valor
    // leído llegaría a la página.
    let lee_secreto = WIFI.replace(
        "lee = \"nombre\"\ntipo = \"texto\"",
        "lee = \"key_phrase\"\ntipo = \"texto\"",
    );
    falla_con(
        &fallos(&lee_secreto, ""),
        "wifi.red.nombre",
        "el elemento leído key_phrase es secreto y el campo no es `secreto`",
    );
    // Campo secreto sobre un parámetro que no lo es.
    let falso = WIFI.replace(
        "lee = \"nombre\"\ntipo = \"texto\"",
        "lee = \"nombre\"\ntipo = \"secreto\"",
    );
    falla_con(
        &fallos(&falso, ""),
        "wifi.red.nombre",
        "campo `secreto` sobre nombre, que no es un parámetro secreto",
    );
    // `wlPassphrase` como secreto sí vale (lo dice la máscara).
    let bien = WIFI
        .replace("parametro = \"nombre\"", "parametro = \"wlPassphrase\"")
        .replace(
            "lee = \"nombre\"\ntipo = \"texto\"",
            "lee = \"nombre\"\ntipo = \"secreto\"",
        );
    assert!(fallos(&bien, "").is_empty(), "{:#?}", fallos(&bien, ""));
}

/// El id de una instancia sale tal cual hacia la interfaz: el parámetro de
/// instancia de una lista (de su escritura o de su lectura) no puede ser
/// secreto.
#[test]
fn rechaza_id_de_lista_secreto() {
    let lista = WIFI.replace("nivel = \"avanzado\"", "nivel = \"avanzado\"\nlista = true");
    // De la escritura.
    let escritura = Catalogo::from_toml(&FUNCIONES.replace(
        "riesgo = \"medio\"",
        "riesgo = \"medio\"\nlista = { id_param = \"key_phrase\" }",
    ))
    .unwrap();
    let f = comprobar(&cargar(&[("wifi", &lista)], ""), &escritura, &mascara());
    falla_con(&f, "wifi.avanzado", "key_phrase");
    // De la lectura (con la de la escritura válida).
    let lectura = Catalogo::from_toml(
        &FUNCIONES
            .replace(
                "riesgo = \"medio\"",
                "riesgo = \"medio\"\nlista = { id_param = \"max_clientes\" }",
            )
            .replacen(
                "riesgo = \"bajo\"",
                "riesgo = \"bajo\"\nlista = { id_param = \"x_psk\" }",
                1,
            ),
    )
    .unwrap();
    let f = comprobar(&cargar(&[("wifi", &lista)], ""), &lectura, &mascara());
    falla_con(&f, "wifi.avanzado", "x_psk");
    // Sin `lista = true` en el ajuste, la regla no aplica.
    let f = comprobar(&cargar(&[("wifi", WIFI)], ""), &lectura, &mascara());
    assert!(f.is_empty(), "{f:#?}");
}

#[test]
fn riesgo_es_el_mayor() {
    let c = cargar(&[("wifi", WIFI), ("red_local", RED_LOCAL)], "");
    let f = funciones();
    // `wifi.red` solo escribe con `cbSetX` (medio): `clave_basica`, de
    // `te_x.wl` (alto), es de solo lectura.
    assert_eq!(riesgo(c.ajuste("wifi.red").unwrap(), &f), Riesgo::Medio);
    // Con un campo editable de `te_x.wl`, alto.
    let con_basica = WIFI.replace(
        "fijos = { x_id = \"1\" }\n",
        "\n[[ajuste.campo]]\nid = \"nombre_basico\"\n\
         escribe = { funcion = \"te_x.wl\", parametro = \"wlSsid\" }\nlee = \"nombre\"\ntipo = \"texto\"\n",
    );
    let c2 = cargar(&[("wifi", &con_basica)], "");
    assert_eq!(riesgo(c2.ajuste("wifi.red").unwrap(), &f), Riesgo::Alto);
    assert_eq!(
        riesgo(c.ajuste("wifi.avanzado").unwrap(), &f),
        Riesgo::Medio
    );
    // Sin campos (solo lectura), bajo.
    let solo = cargar(
        &[(
            "red_local",
            "[[ajuste]]\nid = \"red_local.dispositivos\"\ntema = \"red_local\"\n\
           nivel = \"basico\"\ncomponente = \"dispositivos\"\nleer = { funcion = \"cbGetX\" }\n",
        )],
        "",
    );
    assert_eq!(riesgo(&solo.todos()[0], &f), Riesgo::Bajo);
}

/// Un secreto no puede ser `opcional`: al enviarlo vacío se vaciaría la
/// clave del router.
#[test]
fn secreto_no_puede_ser_opcional() {
    let malo = WIFI.replace(
        "lee = \"key_phrase\"\ntipo = \"secreto\"\nvalidar = { min = 8, max = 63 }",
        "lee = \"key_phrase\"\ntipo = \"secreto\"\nopcional = true\nvalidar = { min = 8, max = 63 }",
    );
    assert_ne!(malo, WIFI, "el reemplazo tiene que casar");
    falla_con(&fallos(&malo, ""), "wifi.red.clave", "`opcional`");
}
