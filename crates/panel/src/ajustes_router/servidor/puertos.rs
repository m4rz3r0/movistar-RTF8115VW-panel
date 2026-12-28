//! Reglas de puertos: partes de una regla y su comprobación con el router.

use super::lectura::lista;
use super::lecturas_peticion::LecturasPeticion;
use super::red_local::sin_leer;

use super::*;

/// Peticiones en que se parte `p`: una regla de puertos nueva con
/// «Ambos» ([`AMBOS`]) son dos, una TCP y una UDP, porque el router
/// admite un solo protocolo por regla; van en el mismo grupo (un
/// diálogo, un deshacer). El resto, `p` sola.
pub(crate) fn partes(a: &Ajuste, p: &PeticionAjuste) -> Vec<PeticionAjuste> {
    let ambos = p.valores.get("protocolo").map(|v| v.trim()) == Some(AMBOS);
    if a.componente != Some(Componente::Puertos) || p.borrar || !ambos {
        return vec![p.clone()];
    }
    Protocolo::Ambos
        .claves()
        .iter()
        .map(|clave| {
            let mut q = p.clone();
            q.valores.insert("protocolo".into(), (*clave).to_owned());
            q
        })
        .collect()
}

/// Comprueba una regla de puertos de `p` con lo que tiene ahora el
/// router y devuelve su nombre (para el resumen).
/// - «Ambos» solo vale al crear (400).
/// - Al editar o borrar, la regla tiene que existir (400), la página
///   tiene que decir lo que la identifica ([`IDENTIFICAN_REGLA`] en
///   `esperados`; si falta algo, 400) y tiene que coincidir (si no, 409:
///   otra sesión la cambió).
/// - Si hay que validarla ([`valida_la_regla`]), como la página
///   ([`validar_regla`]), con la red y las reglas del router; lo que no
///   se cambia es lo de la regla. Una nueva necesita todos sus campos.
///   Error 400 junto al campo. Los formatos ya están validados.
///
/// Lo que lee del router sale de `lecturas` (una vez por petición).
pub(super) async fn comprobar_regla(
    state: &AppState,
    a: &Ajuste,
    p: &PeticionAjuste,
    lecturas: &mut LecturasPeticion,
) -> Result<Option<String>, ServerFnError> {
    let prefijo = prefijo_i18n(a);
    let invalida = |motivo: &str| {
        tracing::warn!("ajustes: {}: {motivo}", a.id);
        fallo(StatusCode::BAD_REQUEST, t!("ajustes-error-invalida"))
    };
    let ambos = p.valores.get("protocolo").map(|v| v.trim()) == Some(AMBOS);
    if ambos && p.instancia.is_some() {
        return Err(invalida("«ambos» solo al crear una regla"));
    }
    let params: Vec<(&str, &str)> = a
        .leer
        .params
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let n = lecturas
        .llamar(state, &a.leer.funcion, &params)
        .await
        .map_err(|e| sin_leer("las reglas de puertos", e))?;
    let instancias = lista(&state.catalogo, a, &prefijo, n).ok_or_else(|| {
        tracing::warn!("ajustes: {}: reglas sin su id", a.id);
        fallo(StatusCode::BAD_GATEWAY, t!("ajustes-error-lectura"))
    })?;
    let actual = match &p.instancia {
        None => None,
        Some(id) => Some(
            instancias
                .iter()
                .find(|i| i.id == *id)
                .ok_or_else(|| invalida("la regla no existe"))?,
        ),
    };
    // Al editar o borrar, lo que identifica la regla es obligatorio:
    // sin ello no se sabe si sigue siendo la misma.
    let modelo = state.catalogo.modelo();
    if let Some(i) = actual {
        for campo in IDENTIFICAN_REGLA {
            if !crate::ajustes_router::reglas::identifica_en(Some("puertos"), campo, &modelo) {
                continue;
            }
            let esperado = p
                .esperados
                .get(campo)
                .ok_or_else(|| invalida("editar o borrar sin lo que identifica la regla"))?;
            if esperado.trim() != valor_de(&i.campos, campo) {
                return Err(fallo(
                    StatusCode::CONFLICT,
                    t!("ajuste-puertos-reglas-error-cambiada"),
                ));
            }
        }
    }
    let valor = |campo: &str| {
        p.valores
            .get(campo)
            .filter(|_| !p.borrar)
            .map(|v| v.trim().to_owned())
            .or_else(|| actual.map(|i| valor_de(&i.campos, campo)))
            .filter(|v| !v.is_empty())
    };
    let detalle = valor("nombre");
    if !valida_la_regla(p) {
        return Ok(detalle);
    }
    let campo = |id: &str| a.campo(id).expect("campo de la regla");
    let exigir =
        |id: &str| valor(id).ok_or_else(|| error_valor(&prefijo, campo(id), &ErrorValor::Vacio));
    let puerto = |id: &str| {
        exigir(id)?.parse::<u16>().map_err(|_| {
            let c = campo(id);
            let (min, max) = (c.validar.and_then(|v| v.min), c.validar.and_then(|v| v.max));
            error_valor(&prefijo, c, &ErrorValor::FueraDeRango { min, max })
        })
    };
    // El nombre, si este router lo guarda (el RTF8316VW no manda `desc`).
    let modelo = state.catalogo.modelo();
    let guarda_el_nombre = state
        .catalogo
        .funcion(ESCRITURA_REGLA)
        .and_then(|f| f.parametro("desc"))
        .is_none_or(|q| q.nombre_en(&modelo).is_some());
    if guarda_el_nombre {
        exigir("nombre")?;
    }
    let regla = ReglaPuertos {
        id: p.instancia.clone(),
        nombre: detalle.clone().unwrap_or_default(),
        protocolo: Protocolo::de_clave(&exigir("protocolo")?)
            .ok_or_else(|| error_valor(&prefijo, campo("protocolo"), &ErrorValor::Opcion))?,
        externo: rango_leido(puerto("externo_desde")?, puerto("externo_hasta")?),
        interno: rango_leido(puerto("interno_desde")?, puerto("interno_hasta")?),
        ip: exigir("destino")?
            .parse()
            .map_err(|_| error_valor(&prefijo, campo("destino"), &ErrorValor::Ip))?,
        activa: valor("activa").as_deref() == Some("true"),
    };
    let existentes: Vec<ReglaPuertos> = instancias.iter().filter_map(regla_de).collect();
    let lan = lecturas
        .lan_ipv4(state)
        .await
        .map_err(|e| sin_leer("la red de casa", e))?
        .ok_or_else(|| {
            tracing::warn!("ajustes: el router no da su IP en la red de casa");
            fallo(StatusCode::BAD_GATEWAY, t!("ajustes-error-lectura"))
        })?;
    validar_regla(&regla, &existentes, lan).map_err(|e| {
        let etiqueta = crate::ui::i18n::traducir(&format!("{prefijo}-{}", e.campo()), None);
        fallo(
            StatusCode::BAD_REQUEST,
            format!("{etiqueta}: {}", e.texto(lan.0)),
        )
    })?;
    Ok(detalle)
}

/// Escritura de las reglas de puertos.
const ESCRITURA_REGLA: &str = "cbSetNatPortMapping";

/// La interfaz IP de la conexión a internet (`ip_intf_id`), como la elige
/// el gestor; `None` si no se sabe cuál es.
async fn interfaz_de_internet(state: &AppState) -> Option<String> {
    let c = &state.hgu;
    let conns = hgu::read::wan(c).await.ok()?;
    let conn = match state.wan_en(&conns) {
        Some(n) => conns.iter().find(|x| x.name == n),
        None => {
            let ruta = hgu::read::ruta_por_defecto(c).await.ok().flatten();
            hgu::deteccion::elegir_wan(&conns, ruta.as_deref())
        }
    }?;
    Some(conn.ip_intf_id.clone()).filter(|id| !id.is_empty() && id != "-1")
}

/// Completa los pasos de `grupo` que escriben una regla de puertos como la
/// web del router:
/// - Llevan la interfaz de internet (`ip_intf_id`, el desplegable de la
///   web) al crearla, o al editar una que no la tiene (`-1`, las que creaba
///   antes el panel): sin ella el router la guarda, pero no la aplica.
/// - Con un solo puerto (desde = hasta), los dos «hasta» van a 0, como los
///   manda la web.
///
/// Error 409 si hay que poner la interfaz y no se sabe cuál es la de
/// internet.
pub(super) async fn completar_regla(
    state: &AppState,
    a: &Ajuste,
    p: &PeticionAjuste,
    grupo: &mut GrupoRequest,
    lecturas: &mut LecturasPeticion,
) -> Result<(), ServerFnError> {
    if a.componente != Some(Componente::Puertos) || p.borrar {
        return Ok(());
    }
    let falta_interfaz = match &p.instancia {
        None => true,
        Some(id) => {
            let n = lecturas
                .llamar(state, &a.leer.funcion, &[])
                .await
                .map_err(|e| sin_leer("las reglas de puertos", e))?;
            let leidas =
                super::lectura::instancias_con_id(&state.catalogo, a, n).unwrap_or_default();
            leidas
                .iter()
                .find(|(i, _)| i == id)
                .and_then(|(_, l)| l.get("ip_intf_id"))
                .is_none_or(|v| v.trim().is_empty() || v.trim() == "-1")
        }
    };
    let interfaz = if falta_interfaz {
        Some(interfaz_de_internet(state).await.ok_or_else(|| {
            tracing::warn!(
                "ajustes: {}: no se sabe cuál es la conexión a internet",
                a.id
            );
            fallo(
                StatusCode::CONFLICT,
                t!("ajuste-puertos-reglas-error-sin-internet"),
            )
        })?)
    } else {
        None
    };
    for paso in grupo
        .pasos
        .iter_mut()
        .filter(|x| x.req.funcion == ESCRITURA_REGLA)
    {
        let v = &mut paso.req.valores;
        if let Some(id) = &interfaz {
            v.insert("ip_intf_id".into(), id.clone());
        }
        un_solo_puerto_como_la_web(v);
    }
    Ok(())
}

/// Con un solo puerto (el «desde» y el «hasta» de internet iguales), los
/// dos «hasta» van a 0, como los manda la web del router.
pub(crate) fn un_solo_puerto_como_la_web(v: &mut BTreeMap<String, String>) {
    let (desde, hasta) = ("ext_l4_port_min_value", "ext_l4_port_max_value");
    let igual = matches!((v.get(desde), v.get(hasta)), (Some(a), Some(b)) if a.trim() == b.trim());
    if igual {
        v.insert(hasta.into(), "0".into());
        v.insert("int_l4_port_max_value".into(), "0".into());
    }
}
