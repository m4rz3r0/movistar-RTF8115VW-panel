//! La página de un tema de una sola lectura: elementos, resumen y acciones.

use super::derivados::{self, Contexto};
use super::*;
use crate::ui::comun::EstadoVisual;
use crate::ui::i18n::traducir;
use ajustes::{
    CatalogoAjustes, Elemento, PREFIJO_DERIVADO, clave_accion, clave_papel, partir_referencia,
};

mod recomendacion;

pub(super) use recomendacion::pendiente;
use recomendacion::recomendacion;

pub(in crate::ajustes_router) async fn leer_tema(
    tema: String,
    fresca: bool,
) -> Result<PaginaTema, ServerFnError> {
    let (state, _) = preparar().await?;
    let tema = Tema::from_slug(&tema)
        .ok_or_else(|| fallo(StatusCode::NOT_FOUND, t!("ajustes-error-tema")))?;
    let del_tema: Vec<&Ajuste> = state.ajustes.por_tema(tema).collect();
    let claves: Vec<Clave> = del_tema.iter().map(|a| clave(a)).collect();
    // Una sola tanda: las de los ajustes y las que piden los derivados.
    let todas: Vec<Clave> = claves
        .iter()
        .cloned()
        .chain(derivados::claves_extra(tema, &del_tema))
        .collect();
    if fresca {
        state.lecturas.olvidar(&todas);
    }
    let mut leidas = state.lecturas.leer(&state.hgu, &todas).await;
    if let Some(Ok(n)) = leidas.get_mut(&super::red_local::clave_hosts()) {
        let fichas = crate::dispositivos::servidor::para_pintar(&state.db).await;
        crate::dispositivos::servidor::poner_en_lista(n, &fichas);
    }
    let leido_hace_s = state.lecturas.edad(&todas).as_secs();
    let apagadas = match tema {
        Tema::Wifi => derivados::wifi::apagadas_desde(&state.db).await,
        _ => HashMap::new(),
    };
    let nodos: Vec<Option<&XmlNode>> = claves
        .iter()
        .map(|c| leidas.get(c).and_then(|r| r.as_ref().ok()))
        .collect();
    let mut vistas: Vec<AjusteVista> = del_tema
        .iter()
        .zip(&claves)
        .map(|(a, c)| vista_leida(&state.catalogo, a, leidas.get(c)))
        .collect();
    for (a, v) in del_tema.iter().zip(&mut vistas) {
        super::fuentes::en_ajuste(&state.ajustes, a, v);
    }
    derivados::marcar(&del_tema, &mut vistas, &nodos, &leidas);
    let wan = state.wan_en(&derivados::conexiones(&leidas));
    derivados::marcar_conexiones(&mut vistas, &leidas, wan.as_deref());
    super::dns_propios::aceptar(
        &state.ajustes,
        &mut vistas,
        super::red_local::ip_router(&leidas),
    );
    let ctx = Contexto {
        del_tema: &del_tema,
        nodos: &nodos,
        vistas: &vistas,
        leidas: &leidas,
        apagadas: &apagadas,
        wan: wan.as_deref(),
        desactivadas: crate::validacion_real::del_servidor(&state),
    };
    let (elementos, acciones) = montar(&state.catalogo, &state.ajustes, tema, &ctx);
    let red =
        matches!(tema, Tema::Puertos | Tema::RedLocal).then(|| super::red_local::red_de(&leidas));
    Ok(PaginaTema {
        tema: tema.slug().to_owned(),
        solo_lectura: instancia::solo_lectura(&state.db).await,
        modelo_parcial: crate::validacion_real::modelo_parcial(&state.catalogo),
        foto_de_partida: crate::fotos::hay(&state.db, crate::fotos::TipoFoto::Partida).await,
        elementos,
        acciones,
        leido_hace_s,
        red,
        web_router: instancia::direccion_router(&state.db).await,
    })
}

/// La de 5 GHz primero (la rápida), luego la de 2,4 y la de invitados.
const PARA_PASAR: [(&str, &str); 3] = [
    ("red-5", "wifi.red_5"),
    ("red-24", "wifi.red_24"),
    ("invitados", "wifi.invitados"),
];

pub(in crate::ajustes_router) async fn leer_wifi_para_pasar() -> Result<WifiParaPasar, ServerFnError>
{
    let (state, _) = preparar().await?;
    let redes: Vec<(&str, &Ajuste, Clave)> = PARA_PASAR
        .iter()
        .filter_map(|(e, id)| {
            let a = state.ajustes.por_tema(Tema::Wifi).find(|a| a.id == *id)?;
            Some((*e, a, clave(a)))
        })
        .collect();
    let claves: Vec<Clave> = redes.iter().map(|(_, _, c)| c.clone()).collect();
    let leidas = state.lecturas.leer(&state.hgu, &claves).await;
    if leidas.values().all(Result::is_err) {
        return Err(fallo(StatusCode::BAD_GATEWAY, t!("ajustes-error-lectura")));
    }
    Ok(WifiParaPasar {
        redes: redes
            .into_iter()
            .map(|(e, a, c)| {
                (
                    e.to_owned(),
                    vista_leida(&state.catalogo, a, leidas.get(&c)),
                )
            })
            .collect(),
        web_router: instancia::direccion_router(&state.db).await,
    })
}

/// Id del elemento implícito de un ajuste suelto (`puertos.upnp` →
/// `upnp`).
fn id_implicito(a: &Ajuste) -> String {
    a.id.split_once('.')
        .map_or(a.id.as_str(), |(_, n)| n)
        .replace('_', "-")
}

/// Elementos y acciones del tema con las lecturas de `ctx`. Cada
/// ajuste que no está en un elemento declarado es uno por sí solo, detrás
/// de los declarados.
pub(super) fn montar(
    f: &Catalogo,
    cat: &CatalogoAjustes,
    tema: Tema,
    ctx: &Contexto,
) -> (Vec<ElementoVista>, Vec<AccionVista>) {
    let mut del_catalogo: Vec<Elemento> = cat.elementos_de(tema).cloned().collect();
    let sueltos: Vec<Elemento> = ctx
        .del_tema
        .iter()
        .filter(|a| !del_catalogo.iter().any(|e| e.ajustes.contains(&a.id)))
        .map(|a| Elemento {
            id: id_implicito(a),
            tema,
            ajustes: vec![a.id.clone()],
            papel: None,
            interruptor: None,
            datos: Vec::new(),
            estado: None,
            icono: None,
            fuentes: Vec::new(),
            respaldo: None,
        })
        .collect();
    del_catalogo.extend(sueltos);
    let acciones: Vec<&ajustes::Accion> = cat.acciones_de(tema).collect();
    let vistas: Vec<ElementoVista> = del_catalogo
        .iter()
        .map(|e| elemento(f, cat, &acciones, ctx, e))
        .collect();
    let acciones = acciones
        .iter()
        .map(|a| AccionVista {
            id: a.id.clone(),
            clave: clave_accion(&a.id),
            peligro: a.peligro,
        })
        .collect();
    (vistas, acciones)
}

fn elemento(
    f: &Catalogo,
    cat: &CatalogoAjustes,
    acciones: &[&ajustes::Accion],
    ctx: &Contexto,
    e: &Elemento,
) -> ElementoVista {
    let ajustes: Vec<AjusteVista> = e
        .ajustes
        .iter()
        .filter_map(|id| ctx.vista(id))
        .cloned()
        .collect();
    let lectura = ajustes
        .iter()
        .map(|a| &a.estado)
        .find(|s| matches!(s, EstadoLectura::SinLeer(_)))
        .cloned()
        .unwrap_or(EstadoLectura::Leido);
    let leido = lectura == EstadoLectura::Leido;
    let campo = |r: &str| {
        let (a, c) = partir_referencia(r)?;
        let v = ajustes.iter().find(|v| v.id == a)?;
        Some((v, v.campos.iter().find(|x| x.id == c)?))
    };
    let (estado, texto_estado) = if leido {
        estado(ctx, e)
    } else {
        (EstadoVisual::Peligro, t!("ajustes-estado-sin-leer"))
    };
    let interruptor = e
        .interruptor
        .as_deref()
        .filter(|_| leido)
        .and_then(campo)
        // Sin interruptor si no se puede escribir (p. ej. sin comprobar en
        // el router real): solo se ve el estado.
        .filter(|(_, c)| c.solo_lectura.is_none())
        .and_then(|(v, c)| match c.valor {
            // Apagar corta lo que emite: pregunta antes (con el efecto del
            // ajuste). Encender no corta nada: se aplica sin preguntar.
            ValorLegible::Booleano(encendido) => Some(InterruptorVista {
                ajuste: v.id.clone(),
                campo: c.id.clone(),
                encendido,
                efecto: v.efecto.clone().filter(|_| encendido),
                etiquetas: etiquetas_interruptor(&e.id),
            }),
            _ => None,
        });
    let datos = if leido {
        e.datos
            .iter()
            .filter_map(|d| dato(ctx, e, d, campo))
            .collect()
    } else {
        Vec::new()
    };
    let mut recomendacion = leido
        .then(|| recomendacion(f, cat, acciones, &ajustes))
        .flatten();
    // El cortafuegos: su recomendación solo informa y «No responder al
    // ping» es una acción propia.
    let accion_propia = super::cortafuegos::del_elemento(ctx, e, leido).and_then(|(r, a)| {
        recomendacion = r;
        a
    });
    // Una red de invitados sin separar de la de casa, o la DMZ activa, pesa
    // más que lo que recomienden los campos de la tarjeta (es un riesgo y
    // el panel no puede cambiarlo): solo informa.
    if let Some(r) = derivados::recomendacion_propia(ctx, e).filter(|_| leido) {
        recomendacion = Some(r);
    }
    if let Some(r) = recomendacion.as_mut() {
        super::fuentes::en_recomendacion(cat, e, r);
    }
    let aplicables = acciones
        .iter()
        .filter(|a| leido && se_aplica(a, &ajustes))
        .map(|a| a.id.clone())
        .collect();
    ElementoVista {
        id: e.id.clone(),
        clave: ajustes
            .first()
            .map_or_else(String::new, |a| a.clave.clone()),
        papel: e.papel.as_deref().map(clave_papel),
        ssid: derivados::ssid(ctx, e),
        icono: e.icono.clone(),
        estado,
        texto_estado,
        interruptor,
        datos,
        recomendacion,
        pie: PieVista {
            nota: derivados::nota(ctx, e),
            apagada_desde: derivados::apagada_desde(ctx, e),
            dispositivos: derivados::dispositivos(ctx, e),
        },
        ajustes,
        lectura,
        acciones: aplicables,
        accion_propia,
        desactivadas: ctx.desactivadas,
    }
}

/// ¿Se aplica la acción `a` al elemento con los ajustes `ajustes`? La de una
/// lista, a las instancias de esa lista (si escribe un campo, que se pueda
/// escribir; si borra, que la lista se escriba); las demás, si alguno de
/// sus ajustes que no es lista tiene el campo y se puede escribir.
fn se_aplica(a: &ajustes::Accion, ajustes: &[AjusteVista]) -> bool {
    let escribible = |v: &AjusteVista, id: &str| {
        v.campos
            .iter()
            .any(|c| c.id == id && c.solo_lectura.is_none())
    };
    match &a.lista {
        Some(l) => ajustes.iter().any(|v| {
            v.id == *l
                && if a.borrar {
                    // Borra con la misma función que escribe la lista.
                    crate::validacion_real::escribible(v)
                } else {
                    a.campo.as_deref().is_some_and(|c| escribible(v, c))
                }
        }),
        None => a.campo.as_deref().is_some_and(|c| {
            ajustes
                .iter()
                .filter(|v| !v.lista)
                .any(|v| escribible(v, c))
        }),
    }
}

/// Nombre accesible del interruptor del elemento `id` encendido y apagado,
/// si tiene los suyos (`ajustes-interruptor-<id>-si`/`-no`).
fn etiquetas_interruptor(id: &str) -> Option<(String, String)> {
    let idioma = crate::ui::i18n::idioma_actual();
    let [si, no] = ["si", "no"].map(|s| format!("ajustes-interruptor-{id}-{s}"));
    (i18n::existe(idioma, &si) && i18n::existe(idioma, &no))
        .then(|| (traducir(&si, None), traducir(&no, None)))
}

/// Estado de un elemento leído y el texto de su insignia: su regla del
/// catálogo o, sin ella, ninguno (sin insignia: «Leído» no dice nada).
fn estado(ctx: &Contexto, e: &Elemento) -> (EstadoVisual, String) {
    let regla = e
        .estado
        .as_deref()
        .and_then(|r| r.strip_prefix(PREFIJO_DERIVADO));
    match regla.map(|n| derivados::estado(n, ctx, e)) {
        Some(Ok((estado, clave))) => (estado, traducir(&clave, None)),
        Some(Err(d)) => {
            tracing::error!("ajustes: {}: regla de estado desconocida {}", e.id, d.0);
            (EstadoVisual::Apagada, String::new())
        }
        None => (EstadoVisual::Apagada, String::new()),
    }
}

/// Un dato de la tarjeta: un campo con su valor o un derivado.
fn dato<'v>(
    ctx: &Contexto,
    e: &Elemento,
    d: &str,
    campo: impl Fn(&str) -> Option<(&'v AjusteVista, &'v CampoVista)>,
) -> Option<DatoVista> {
    let Some(nombre) = d.strip_prefix(PREFIJO_DERIVADO) else {
        let (_, c) = campo(d)?;
        return Some(DatoVista {
            clave: c.clave.clone(),
            valor: c.valor.clone(),
            atencion: pendiente(c),
        });
    };
    match derivados::dato(nombre, ctx, e) {
        Ok(valor) => valor.map(|valor| DatoVista {
            clave: format!("ajustes-dato-{nombre}"),
            valor,
            atencion: false,
        }),
        Err(d) => {
            tracing::error!("ajustes: {}: dato derivado desconocido {}", e.id, d.0);
            None
        }
    }
}
