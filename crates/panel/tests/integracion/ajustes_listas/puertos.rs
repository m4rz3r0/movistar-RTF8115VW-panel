//! Reglas de puertos: validación, abrir, editar, borrar y deshacer.

use super::*;

// ------------------------------------------------- puertos en el simulador

/// Reglas de `leer_tema` como `(id, nombre, protocolo, externo_desde,
/// destino)`.
async fn reglas_del_tema(p: &Panel, cookie: &str) -> Vec<[String; 5]> {
    let tema = ok(p, "get_topic", json!({ "tema": "puertos" }), cookie).await;
    let a = crate::comun::ajustes_de(&tema)
        .into_iter()
        .find(|a| a["id"] == "puertos.reglas")
        .unwrap()
        .clone();
    assert_eq!(a["estado"], "Leido", "{a}");
    let valor = |i: &Value, campo: &str| {
        let c = i["campos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == campo)
            .unwrap();
        let v = &c["valor"];
        v["Texto"]
            .as_str()
            .or(v["Opcion"].as_str())
            .unwrap_or_default()
            .to_owned()
    };
    a["instancias"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            [
                i["id"].as_str().unwrap().to_owned(),
                valor(i, "nombre"),
                valor(i, "protocolo"),
                valor(i, "externo_desde"),
                valor(i, "destino"),
            ]
        })
        .collect()
}

async fn preparar_regla(
    p: &Panel,
    cookie: &str,
    instancia: Option<&str>,
    borrar: bool,
    valores: Value,
    esperados: Value,
) -> (u16, String) {
    llamar(
        p,
        "prepare_setting",
        json!({ "p": {
            "ajuste": "puertos.reglas",
            "instancia": instancia,
            "borrar": borrar,
            "valores": valores,
            "esperados": esperados,
        } }),
        Some(cookie),
    )
    .await
}

/// Una regla nueva completa hacia host-2 (192.168.1.62).
fn nueva(protocolo: &str, puerto: &str) -> Value {
    json!({
        "nombre": "Consola",
        "protocolo": protocolo,
        "externo_desde": puerto,
        "externo_hasta": puerto,
        "destino": "192.168.1.62",
        "interno_desde": puerto,
        "interno_hasta": puerto,
        "activa": "true",
    })
}

/// El 400 de una regla que abre un puerto ya abierto.
fn solapa() -> String {
    de_campo(
        "ajuste-puertos-reglas-externo_desde",
        &es("ajuste-puertos-reglas-error-solapa"),
    )
}

/// El 400 de una regla hacia una IP que no es de la red de casa.
fn fuera_de_la_red() -> String {
    let motivo = es_con(
        "ajuste-puertos-reglas-error-fuera",
        &[("router", "192.168.1.1".into())],
    );
    de_campo("ajuste-puertos-reglas-destino", &motivo)
}

/// Lo que identifica la regla 0 de las fixtures (8080 TCP a .75).
fn esperados_0() -> Value {
    json!({ "protocolo": "tcp", "externo_desde": "8080", "destino": "192.168.1.75" })
}

#[tokio::test]
async fn abrir_puerto_y_deshacer() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let antes = reglas_del_tema(&p, &cookie).await;
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("tcp", "9000"), json!({})).await;
    assert_eq!(status, 200, "{body}");
    let g: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(g["titulo"], "ajuste-puertos-reglas-titulo");
    assert_eq!(g["detalle"], "Consola", "{g}");
    assert_eq!(g["pasos"].as_array().unwrap().len(), 1, "{g}");
    let id = aplicar_ajuste(&p, &cookie, &g).await;
    let ahora = reglas_del_tema(&p, &cookie).await;
    assert_eq!(ahora.len(), antes.len() + 1, "{ahora:?}");
    let n = ahora
        .iter()
        .find(|r| r[3] == "9000")
        .expect("la regla nueva");
    assert_eq!(n[1..], ["Consola", "tcp", "9000", "192.168.1.62"]);
    deshacer(&p, &cookie, id).await;
    assert_eq!(reglas_del_tema(&p, &cookie).await, antes);
}

/// «Ambos»: dos reglas (TCP y UDP) en un único grupo, con un solo diálogo y
/// un solo deshacer que borra las dos.
#[tokio::test]
async fn abrir_puerto_en_ambos_es_un_grupo_y_un_deshacer() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let antes = reglas_del_tema(&p, &cookie).await;
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("ambos", "9000"), json!({})).await;
    assert_eq!(status, 200, "{body}");
    let g: Value = serde_json::from_str(&body).unwrap();
    let pasos = g["pasos"].as_array().unwrap();
    assert_eq!(pasos.len(), 2, "{g}");
    let protocolo = |paso: &Value| {
        paso["campos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["campo"] == "ajuste-puertos-reglas-protocolo")
            .map(|c| c["despues"].clone())
    };
    assert_eq!(protocolo(&pasos[0]), Some(json!("tcp")), "{g}");
    assert_eq!(protocolo(&pasos[1]), Some(json!("udp")), "{g}");
    let id = aplicar_ajuste(&p, &cookie, &g).await;
    let ahora = reglas_del_tema(&p, &cookie).await;
    let nuevas: Vec<&[String; 5]> = ahora.iter().filter(|r| r[3] == "9000").collect();
    assert_eq!(nuevas.len(), 2, "{ahora:?}");
    assert!(nuevas.iter().any(|r| r[2] == "tcp") && nuevas.iter().any(|r| r[2] == "udp"));
    assert_ne!(nuevas[0][0], nuevas[1][0], "dos instancias distintas");
    deshacer(&p, &cookie, id).await;
    assert_eq!(reglas_del_tema(&p, &cookie).await, antes);
}

/// Una regla que no vale no se prepara: 400 con el motivo junto a la
/// etiqueta del campo, y nada escrito. Los motivos de `validar_regla` se
/// prueban en `validar_puertos.rs`; aquí, uno de ellos y la regla nueva sin
/// destino, que solo comprueba el servidor.
#[tokio::test]
async fn regla_solapada_da_400() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("tcp", "8080"), json!({})).await;
    assert_eq!(status, 400, "{body}");
    let motivo = solapa();
    assert!(body.contains(&motivo), "{motivo}: {body}");
    let mut sin_destino = nueva("tcp", "9000");
    sin_destino.as_object_mut().unwrap().remove("destino");
    let (status, body) = preparar_regla(&p, &cookie, None, false, sin_destino, json!({})).await;
    assert_eq!(status, 400, "{body}");
    assert!(p.sim.control.writes().is_empty());
}

/// Editar o borrar una regla exige lo que la identifica (protocolo, puerto
/// de internet y destino): sin ello, 400; si el router ya tiene otra cosa,
/// 409; nada escrito. «Ambos» solo vale al crear.
#[tokio::test]
async fn editar_o_borrar_regla_con_esperados() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    for borrar in [true, false] {
        let valores = if borrar {
            json!({})
        } else {
            json!({ "activa": "false" })
        };
        let (status, body) =
            preparar_regla(&p, &cookie, Some("0"), borrar, valores.clone(), json!({})).await;
        assert_eq!(status, 400, "sin esperados, borrar={borrar}: {body}");
        let (status, body) = preparar_regla(
            &p,
            &cookie,
            Some("0"),
            borrar,
            valores.clone(),
            json!({ "protocolo": "tcp", "externo_desde": "8080" }),
        )
        .await;
        assert_eq!(status, 400, "a medias, borrar={borrar}: {body}");
        let (status, body) = preparar_regla(
            &p,
            &cookie,
            Some("0"),
            borrar,
            valores.clone(),
            json!({ "protocolo": "tcp", "externo_desde": "8081", "destino": "192.168.1.75" }),
        )
        .await;
        assert_eq!(status, 409, "otra, borrar={borrar}: {body}");
        let motivo = es("ajuste-puertos-reglas-error-cambiada");
        assert!(body.contains(&motivo), "{body}");
    }
    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        false,
        json!({ "protocolo": "ambos" }),
        esperados_0(),
    )
    .await;
    assert_eq!(status, 400, "ambos al editar: {body}");
    let (status, body) =
        preparar_regla(&p, &cookie, Some("77"), true, json!({}), esperados_0()).await;
    assert_eq!(status, 400, "no existe: {body}");
    assert!(p.sim.control.writes().is_empty());
    // Con lo que tiene, sí; y desactivarla no la valida (su destino ya no
    // está, pero eso no impide apagarla).
    let (status, body) =
        preparar_regla(&p, &cookie, Some("0"), true, json!({}), esperados_0()).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        false,
        json!({ "activa": "false" }),
        esperados_0(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
}

/// «TCP y UDP» con la segunda escritura fallida: el gestor revierte la
/// primera (borra la regla TCP recién creada) y el grupo queda fallido; la
/// lista vuelve a ser la de antes.
#[tokio::test]
async fn ambos_con_la_segunda_escritura_fallida_no_deja_nada() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let antes = reglas_del_tema(&p, &cookie).await;
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("ambos", "9000"), json!({})).await;
    assert_eq!(status, 200, "{body}");
    let g: Value = serde_json::from_str(&body).unwrap();
    p.sim.control.fail_write_n(2);
    let (status, body) = llamar(
        &p,
        "confirm_setting",
        json!({ "token": g["token"], "desmarcados": [] }),
        Some(&cookie),
    )
    .await;
    assert_ne!(status, 200, "{body}");
    esperar_libre(&p).await;
    let historial = p.state.cambios().unwrap();
    let ultimo = historial
        .historial(5)
        .await
        .into_iter()
        .next()
        .expect("el cambio");
    assert_eq!(ultimo.estado, panel::changes::Estado::Fallido, "{ultimo:?}");
    assert_eq!(reglas_del_tema(&p, &cookie).await, antes);
}

/// Editar una regla valida lo que resulta de mezclar lo pedido con lo que
/// tiene el router: chocar con otra regla o salir de la red da 400; un
/// cambio que vale se aplica.
#[tokio::test]
async fn editar_regla_valida_con_lo_del_router() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("tcp", "9000"), json!({})).await;
    assert_eq!(status, 200, "{body}");
    aplicar_ajuste(&p, &cookie, &serde_json::from_str(&body).unwrap()).await;
    let escritas = p.sim.control.writes().len();
    // La 0 al puerto 9000 de internet (el de dentro sigue en 8080).
    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        false,
        json!({ "externo_desde": "9000", "externo_hasta": "9000" }),
        esperados_0(),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    assert!(body.contains(&solapa()), "{body}");
    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        false,
        json!({ "destino": "192.0.2.10" }),
        esperados_0(),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    assert!(body.contains(&fuera_de_la_red()), "{body}");
    assert_eq!(p.sim.control.writes().len(), escritas);
    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        false,
        json!({ "destino": "192.168.1.62" }),
        esperados_0(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    aplicar_ajuste(&p, &cookie, &serde_json::from_str(&body).unwrap()).await;
    let ahora = reglas_del_tema(&p, &cookie).await;
    let r0 = ahora.iter().find(|r| r[0] == "0").unwrap();
    assert_eq!(r0[2..], ["tcp", "8080", "192.168.1.62"]);
}

/// Con un protocolo desconocido no se sabe si choca: cuenta como TCP y UDP
/// a la vez (8080 UDP choca con ella).
#[tokio::test]
async fn protocolo_desconocido_solapa_con_los_dos() {
    let (p, cookie) = PanelPrueba::nuevo()
        .capa(&variante("puertos-protocolo-desconocido"))
        .arrancar_con_gestor()
        .await;
    for protocolo in ["tcp", "udp"] {
        let (status, body) = preparar_regla(
            &p,
            &cookie,
            None,
            false,
            nueva(protocolo, "8080"),
            json!({}),
        )
        .await;
        assert_eq!(status, 400, "{protocolo}: {body}");
        assert!(body.contains(&solapa()), "{body}");
    }
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("udp", "8081"), json!({})).await;
    assert_eq!(status, 200, "{body}");
}

/// «TCP y UDP»: cada paso lleva su título («TCP», «UDP») y el segundo solo
/// lo que cambia respecto al primero (el resto, en su nota).
#[tokio::test]
async fn ambos_con_un_titulo_por_paso() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("ambos", "9000"), json!({})).await;
    assert_eq!(status, 200, "{body}");
    let g: Value = serde_json::from_str(&body).unwrap();
    let pasos = g["pasos"].as_array().unwrap();
    assert_eq!(
        pasos[0]["titulo"], "ajuste-puertos-reglas-protocolo-tcp",
        "{g}"
    );
    assert_eq!(
        pasos[1]["titulo"], "ajuste-puertos-reglas-protocolo-udp",
        "{g}"
    );
    let campos = |i: usize| -> Vec<String> {
        pasos[i]["campos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["campo"].as_str().unwrap().to_owned())
            .collect()
    };
    assert!(campos(0).len() >= 7, "{g}");
    assert_eq!(campos(1), ["ajuste-puertos-reglas-protocolo"], "{g}");
    assert_eq!(pasos[1]["nota"], "ajuste-puertos-reglas-paso-igual", "{g}");
    // Una regla de un solo protocolo no lleva títulos.
    let (_, body) = preparar_regla(&p, &cookie, None, false, nueva("tcp", "9000"), json!({})).await;
    let g: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(g["pasos"][0]["titulo"], Value::Null, "{g}");
}

/// El RTF8316VW cambia por su cuenta la IP de destino de una regla (la
/// lleva por la MAC del dispositivo): ahí la regla se reconoce por lo que
/// abre, y un destino distinto del que vio la página no impide editarla ni
/// borrarla. En el RTF8115VW, sí (409).
#[tokio::test]
async fn en_el_8316_el_destino_no_identifica_la_regla() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let movida = json!({ "protocolo": "tcp", "externo_desde": "8080", "destino": "192.168.1.62" });
    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        false,
        json!({ "activa": "false" }),
        movida.clone(),
    )
    .await;
    assert_eq!(status, 409, "RTF8115VW: {body}");
    p.state.catalogo.fijar_modelo("RTF8316VW");
    for borrar in [false, true] {
        let valores = if borrar {
            json!({})
        } else {
            json!({ "activa": "false" })
        };
        let (status, body) =
            preparar_regla(&p, &cookie, Some("0"), borrar, valores, movida.clone()).await;
        assert_eq!(status, 200, "RTF8316VW, borrar={borrar}: {body}");
    }
    // Otro puerto sigue siendo otra regla.
    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        true,
        json!({}),
        json!({ "protocolo": "tcp", "externo_desde": "8081", "destino": "192.168.1.75" }),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert!(p.sim.control.writes().is_empty());
}

/// Parámetros de la última escritura de `funcion` en el simulador.
fn ultima(p: &Panel, funcion: &str) -> Vec<(String, String)> {
    p.sim
        .control
        .writes()
        .into_iter()
        .rev()
        .find(|(f, _)| f == funcion)
        .map(|(_, ps)| ps)
        .unwrap_or_else(|| panic!("ninguna escritura de {funcion}"))
}

fn de<'a>(ps: &'a [(String, String)], k: &str) -> Option<&'a str> {
    ps.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

/// Una regla nueva va como la manda la web del router: con la interfaz de
/// internet (`ip_intf_id`; sin ella el router la guarda, pero no la aplica)
/// y, con un solo puerto, los dos «hasta» a 0. Con un rango, el rango.
#[tokio::test]
async fn regla_nueva_con_interfaz_de_internet_y_un_solo_puerto_como_la_web() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("tcp", "9000"), json!({})).await;
    assert_eq!(status, 200, "{body}");
    // En el resumen, el «hasta» es el mismo puerto, no un 0.
    let g: Value = serde_json::from_str(&body).unwrap();
    let hasta = g["pasos"][0]["campos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["campo"] == "ajuste-puertos-reglas-externo_hasta")
        .unwrap_or_else(|| panic!("sin el hasta: {g}"));
    assert_eq!(hasta["despues"], "9000", "{hasta}");
    aplicar_ajuste(&p, &cookie, &g).await;
    let ps = ultima(&p, "cbSetNatPortMapping");
    assert_eq!(de(&ps, "ip_intf_id"), Some("2"), "{ps:?}");
    assert_eq!(de(&ps, "ext_l4_port_min_value"), Some("9000"), "{ps:?}");
    assert_eq!(de(&ps, "ext_l4_port_max_value"), Some("0"), "{ps:?}");
    assert_eq!(de(&ps, "int_l4_port_max_value"), Some("0"), "{ps:?}");
    // En la lista se ve como un solo puerto.
    let reglas = reglas_del_tema(&p, &cookie).await;
    assert!(reglas.iter().any(|r| r[3] == "9000"), "{reglas:?}");

    let mut rango = nueva("udp", "27015");
    rango["externo_hasta"] = json!("27030");
    rango["interno_hasta"] = json!("27030");
    let (status, body) = preparar_regla(&p, &cookie, None, false, rango, json!({})).await;
    assert_eq!(status, 200, "{body}");
    aplicar_ajuste(&p, &cookie, &serde_json::from_str(&body).unwrap()).await;
    let ps = ultima(&p, "cbSetNatPortMapping");
    assert_eq!(de(&ps, "ext_l4_port_max_value"), Some("27030"), "{ps:?}");
    assert_eq!(de(&ps, "int_l4_port_max_value"), Some("27030"), "{ps:?}");
}

/// Una regla sin interfaz de internet (`ip_intf_id` -1, como las que creaba
/// antes el panel) sale en la lista como «No se aplica» si está activada; al
/// editarla, el panel le pone la interfaz. Una que la tiene no se toca.
#[tokio::test]
async fn regla_sin_interfaz_se_avisa_y_se_arregla_al_editarla() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    p.state
        .hgu
        .write(
            "natportmap.asp",
            "cbSetNatPortMapping",
            &[
                ("nat_port_mapping_id", "0"),
                ("ip_intf_id", "-1"),
                ("opr_status", "3"),
            ],
        )
        .await
        .unwrap();
    p.state.lecturas.invalidar();
    let pagina = crate::comun::leer(&p, &cookie, "puertos").await;
    let regla = pagina["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|e| e["ajustes"].as_array().unwrap())
        .filter(|a| a["id"] == "puertos.reglas")
        .flat_map(|a| a["instancias"].as_array().unwrap())
        .find(|i| i["id"] == "0")
        .unwrap_or_else(|| panic!("sin la regla 0: {pagina}"));
    let en_marcha = regla["campos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == "en_marcha")
        .unwrap_or_else(|| panic!("sin en_marcha: {regla}"));
    assert_eq!(
        en_marcha["valor"],
        json!({ "Opcion": "no_aplicada" }),
        "{en_marcha}"
    );

    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        false,
        json!({ "destino": "192.168.1.62" }),
        esperados_0(),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    aplicar_ajuste(&p, &cookie, &serde_json::from_str(&body).unwrap()).await;
    let ps = ultima(&p, "cbSetNatPortMapping");
    assert_eq!(de(&ps, "ip_intf_id"), Some("2"), "{ps:?}");

    // Ya con su interfaz, editarla no la cambia (va la leída).
    let (status, body) = preparar_regla(
        &p,
        &cookie,
        Some("0"),
        false,
        json!({ "activa": "false" }),
        json!({ "protocolo": "tcp", "externo_desde": "8080", "destino": "192.168.1.62" }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let g: Value = serde_json::from_str(&body).unwrap();
    assert!(!g.to_string().contains("ip_intf_id"), "{g}");
}

/// Una regla de un solo puerto guardada como la web (el «hasta» a 0) es ese
/// puerto: otra que lo abre choca con ella.
#[tokio::test]
async fn hasta_cero_es_un_solo_puerto_al_comprobar_solapes() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    p.state
        .hgu
        .write(
            "natportmap.asp",
            "cbSetNatPortMapping",
            &[
                ("nat_port_mapping_id", "0"),
                ("ext_l4_port_max_value", "0"),
                ("int_l4_port_max_value", "0"),
            ],
        )
        .await
        .unwrap();
    p.state.lecturas.invalidar();
    let (status, body) =
        preparar_regla(&p, &cookie, None, false, nueva("tcp", "8080"), json!({})).await;
    assert_eq!(status, 400, "{body}");
    // Y se lee como «8080», no «8080–0».
    let reglas = reglas_del_tema(&p, &cookie).await;
    assert!(reglas.iter().any(|r| r[3] == "8080"), "{reglas:?}");
}

/// En el RTF8316VW (su web no manda el nombre de una regla) el nombre no es
/// obligatorio, no viaja y la página lo da como dato que no se guarda.
#[tokio::test]
async fn en_el_8316_la_regla_no_pide_nombre() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    p.state.catalogo.fijar_modelo("RTF8316VW");
    let mut sin_nombre = nueva("tcp", "9001");
    sin_nombre.as_object_mut().unwrap().remove("nombre");
    let (status, body) = preparar_regla(&p, &cookie, None, false, sin_nombre, json!({})).await;
    assert_eq!(status, 200, "{body}");
    aplicar_ajuste(&p, &cookie, &serde_json::from_str(&body).unwrap()).await;
    let ps = ultima(&p, "cbSetNatPortMapping");
    assert_eq!(de(&ps, "desc"), None, "{ps:?}");
    let pagina = crate::comun::leer(&p, &cookie, "puertos").await;
    assert!(
        pagina
            .to_string()
            .contains("campo-no-lo-guarda-este-router"),
        "{pagina}"
    );
}

/// Activar una regla que el router guarda pero no aplica (`opr_status` 3)
/// no queda «Aplicado»: el router no muestra el cambio, y se dice por qué.
#[tokio::test]
async fn regla_activada_que_el_router_no_aplica_no_queda_aplicada() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    p.state
        .hgu
        .write(
            "natportmap.asp",
            "cbSetNatPortMapping",
            &[
                ("nat_port_mapping_id", "0"),
                ("adm_state", "0"),
                ("ip_intf_id", "-1"),
            ],
        )
        .await
        .unwrap();
    p.state.lecturas.invalidar();
    let prep = ok(
        &p,
        "prepare_change",
        json!({ "peticion": { "funcion": "cbSetNatPortMapping", "instancia": "0",
            "valores": [["adm_state", "1"]], "borrar": false } }),
        &cookie,
    )
    .await;
    let (status, body) = llamar(
        &p,
        "confirm_change",
        json!({ "token": prep["token"], "palabra": null }),
        Some(&cookie),
    )
    .await;
    assert_eq!(status, 502, "{body}");
    let motivo = es("motivo-regla-no-aplicada");
    assert!(body.contains(&motivo), "{body}");
}
