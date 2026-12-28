//! Páginas de los temas: sin nombres de la API a la vista, secretos y textos.

use super::*;

// ------------------------------------------------- páginas /ajustes/<tema>

/// La página `ruta` como la pide el navegador: estado y HTML.
async fn pagina(p: &Panel, cookie: &str, ruta: &str) -> (u16, String, String) {
    let resp = send(
        &p.app,
        axum::http::Request::get(ruta)
            .header("cookie", cookie)
            .header("accept", "text/html")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    let status = resp.status().as_u16();
    let location = resp
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned())
        .unwrap_or_default();
    (status, location, body_text(resp).await)
}

/// Texto que se lee en pantalla (o en voz alta) de un trozo de HTML: el de
/// fuera de las etiquetas y los atributos que se leen.
fn texto_legible(html: &str) -> String {
    let atributos =
        regex::Regex::new(r#"\b(?:aria-label|title|placeholder|alt)="([^"]*)""#).unwrap();
    let mut out: String = atributos
        .captures_iter(html)
        .map(|c| format!("{} ", &c[1]))
        .collect();
    let etiquetas = regex::Regex::new(r"<[^>]*>").unwrap();
    out.push_str(&etiquetas.replace_all(html, " "));
    out
}

/// Nombres de parámetro del catálogo de ajustes (lecturas, fijos, campos y
/// sus `ademas`).
fn parametros_del_catalogo() -> Vec<String> {
    let c = ajustes::CatalogoAjustes::load().unwrap();
    let mut nombres = std::collections::BTreeSet::new();
    for a in c.todos() {
        nombres.extend(a.leer.params.iter().map(|(k, _)| k.clone()));
        nombres.extend(a.fijos.keys().cloned());
        for x in &a.campos {
            nombres.insert(x.lee.clone());
            nombres.extend(x.escribe.iter().map(|e| e.parametro.clone()));
            for ad in &x.ademas {
                nombres.insert(ad.parametro.clone());
                nombres.insert(ad.lee.clone());
            }
        }
    }
    nombres.into_iter().collect()
}

/// Palabras corrientes que también son parámetros (las mismas que deja
/// pasar `ajustes::catalogo_real`; «DMZ», el nombre corriente de la
/// función, que Puertos lee con el parámetro `dmz`).
const FORMAS_CORRIENTES: [&str; 10] = [
    "account",
    "Account",
    "DMZ",
    "all",
    "All",
    "beamforming",
    "isolation",
    "password",
    "Password",
    "WMM",
];

#[tokio::test]
async fn pagina_tema_sin_nombres_de_api_fuera_de_detalles() {
    // La regla de puertos de las fixtures se llama «desc-1» (el seudónimo
    // del simulador), que se lee como el parámetro `desc`: aquí lleva otro
    // nombre que el simulador admite («Default»), que no es de la API.
    let (p, cookie) = PanelPrueba::nuevo()
        .capa(&variante("puertos-nombre"))
        .arrancar_con_gestor()
        .await;
    let funcion = regex::Regex::new(r"\bcb[A-Z]\w+").unwrap();
    let pagina_api = regex::Regex::new(r"\bte_\w+\.(asp|cmd|cgi|wl)\b").unwrap();
    let parametros: Vec<regex::Regex> = parametros_del_catalogo()
        .iter()
        .map(|n| regex::Regex::new(&format!(r"(?i)\b{}\b", regex::escape(n))).unwrap())
        .collect();
    // En los temas en rejilla, los detalles técnicos van en el detalle
    // abierto de un elemento (y, cerrado, ni eso).
    let en_rejilla = ["wifi", "internet", "seguridad", "telefono", "sistema"];
    for tema in [
        "wifi",
        "wifi/network-24",
        "ports",
        "local-network",
        "internet",
        "internet/ddns",
        "security/remote-management",
        "security/firewall",
        "phone/line",
        "system/time",
    ] {
        let ruta = format!("/settings/{tema}");
        let (status, _, html) = pagina(&p, &cookie, &ruta).await;
        assert_eq!(status, 200, "{ruta}: {html}");
        let (sin_detalles, detalles) =
            partir(&html, r#"<details class="detalles-tecnicos""#, "</details>");
        assert!(
            en_rejilla.contains(&tema) || !detalles.is_empty(),
            "{ruta}: sin detalles técnicos"
        );
        // Los datos de la hidratación (`<script>`) no se pintan: llevan los
        // detalles técnicos para hidratar sus bloques plegados.
        let (visible, _) = partir(&sin_detalles, "<script", "</script>");
        let api: Vec<&str> = funcion
            .find_iter(&visible)
            .chain(pagina_api.find_iter(&visible))
            .map(|m| m.as_str())
            .collect();
        assert!(
            api.is_empty(),
            "{ruta}: {api:?} fuera de los detalles técnicos"
        );
        let texto = texto_legible(&visible);
        for p in &parametros {
            for m in p.find_iter(&texto) {
                assert!(
                    FORMAS_CORRIENTES.contains(&m.as_str()),
                    "{ruta}: parámetro «{}» en el texto",
                    m.as_str()
                );
            }
        }
        if tema == "wifi/red-24" {
            assert!(
                detalles.iter().any(|d| d.contains("cbSetWifiAccPt")),
                "{ruta}: {detalles:#?}"
            );
        }
    }
}

/// La página lleva el valor de sus
/// secretos para el campo censurado con el ojo: solo en el `value` de ese
/// campo (y en los datos de la página), nunca como texto a la vista.
#[tokio::test]
async fn pagina_tema_con_el_secreto_solo_en_su_campo() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let clave = "clave-conocida-del-sim-7";
    escribir_red_24(&p, &[("key_phrase", clave)]).await;
    let (status, _, html) = pagina(&p, &cookie, "/settings/wifi/network-24").await;
    assert_eq!(status, 200, "{html}");
    let (fuera, _) = partir(&html, "<script", "</script>");
    let en_value = format!("value=\"{clave}\"");
    assert!(fuera.contains(&en_value), "en su campo");
    assert_eq!(
        fuera.matches(clave).count(),
        fuera.matches(&en_value).count(),
        "solo en el value de su campo"
    );
}

#[tokio::test]
async fn tema_desconocido_no_encontrada() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let (status, _, html) = pagina(&p, &cookie, "/settings/no-existe").await;
    assert_eq!(status, 404, "{html}");
    assert!(html.contains(&es("comun-no-encontrada")), "{html}");
    assert!(p.sim.control.writes().is_empty());
}

/// Con el espejo apagado, la toma se ve como «Ninguna» (no como un valor
/// no reconocido) y no cuenta como elegida al encenderlo.
#[tokio::test]
async fn espejo_apagado_es_ninguna() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let tema = leer(&p, &cookie, "sistema").await;
    let puerto = campo(ajuste(&tema, "sistema.diagnostico"), "puerto");
    assert_eq!(puerto["valor"], json!({ "Opcion": "ninguna" }), "{puerto}");
    assert_eq!(puerto["sin_eleccion"], true, "{puerto}");
    let (status, body) = preparar_ajuste(
        &p,
        &cookie,
        "sistema.diagnostico",
        json!({ "espejo": "true", "puerto": "ninguna" }),
    )
    .await;
    assert_eq!(status, 400, "{body}");
    let puerto = es("ajuste-sistema-diagnostico-puerto");
    let espejo = es("ajuste-sistema-diagnostico-espejo");
    let motivo = es_con("ajustes-error-requiere", &[("campo", espejo.into())]);
    assert!(body.contains(&format!("{puerto}: {motivo}")), "{body}");
    let (_, _, html) = pagina(&p, &cookie, "/settings/system").await;
    let desconocido = es_con("ajustes-valor-desconocido", &[("valor", "0".into())]);
    assert!(!html.contains(&desconocido), "{html}");
}

/// Un elemento que no existe en la dirección (tampoco como fila de una
/// lista): se dice; en un tema que no existe, «página no encontrada».
#[tokio::test]
async fn elemento_desconocido_en_la_direccion() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let (status, _, html) = pagina(&p, &cookie, "/settings/wifi/nada").await;
    assert_eq!(status, 200, "{html}");
    let no_existe = |id: &str| es_con("ajustes-elemento-no-existe", &[("id", id.into())]);
    assert!(html.contains(&no_existe("nada")), "{html}");
    assert!(!html.contains(r#"class="detalle""#), "{html}");
    // En una lista, igual: ni la fila ni el detalle existen.
    let (status, _, html) = pagina(&p, &cookie, "/settings/ports/x").await;
    assert_eq!(status, 200, "{html}");
    assert!(html.contains(&no_existe("x")), "{html}");
    assert!(!html.contains("detalle-lateral"), "{html}");
    // Un tema que no existe, aunque lleve elemento: página no encontrada.
    let (status, _, html) = pagina(&p, &cookie, "/settings/nada/x").await;
    assert_eq!(status, 404, "{html}");
    assert!(html.contains(&es("comun-no-encontrada")), "{html}");
}

/// En el detalle, lo que solo se consulta: la contraseña del router lleva
/// el enlace a donde se cambia, sin «Guardar cambios». Lo que se edita (la
/// hora), sí lo tiene.
#[tokio::test]
async fn detalle_de_lo_que_solo_se_consulta() {
    let (p, cookie) = PanelPrueba::nuevo().arrancar_con_gestor().await;
    let guardar = &es("ajustes-guardar-cambios");
    let (status, _, html) = pagina(&p, &cookie, "/settings/security/router-password").await;
    assert_eq!(status, 200, "{html}");
    let (visible, _) = partir(&html, "<script", "</script>");
    assert!(visible.contains(r#"class="detalle""#), "{visible}");
    assert!(visible.contains("#router-cambiar-contrasena"), "{visible}");
    assert!(!visible.contains(guardar), "{visible}");
    let (_, _, html) = pagina(&p, &cookie, "/settings/system/time").await;
    let (visible, _) = partir(&html, "<script", "</script>");
    assert!(visible.contains(guardar), "{visible}");
}
