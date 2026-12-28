//! Sección «Ajustes» (`/settings/<tema>`): los ajustes del router agrupados
//! por temas en lenguaje claro. `/settings` lleva a Internet.
//!
//! Cada tema es una lista de elementos en una línea ([`tarjeta`]); al
//! abrir uno sale su detalle ([`detalle`], `/settings/<tema>/<elemento>`).
//! En Puertos y Red local, lo que puede crecer a decenas (las reglas, las IP
//! fijas y los dispositivos) va delante, en listas con columnas ([`lista`]).
//! Los cambios se siguen en la propia línea y en un aviso con «Deshacer»
//! ([`aviso`]). Un tema que no existe es «página no encontrada».

mod aviso;
mod cabecera;
mod campo;
mod conexion;
mod consulta;
mod copia;
mod cortafuegos;
mod detalle;
mod dispositivos;
mod edicion;
mod foto;
mod fuentes;
mod lista;
mod nota_tema;
mod piezas;
mod puertos;
mod registro;
mod rejilla;
mod reservas;
mod seleccion;
mod sin_guardar;
mod tarjeta;
mod tras_borrar;

use crate::ajustes_router::leer_tema;
use crate::t;
use crate::ui::i18n::traducir;
use crate::ui::texto_error;
use crate::ui::{Estado, IconoEstado};
use ajustes::Tema;
use cabecera::{Lectura, cabecera};
use leptos::prelude::*;
use leptos_router::{
    components::Outlet,
    hooks::{use_location, use_params_map},
};
use rejilla::{ContenidoRejilla, esqueleto};
use std::time::Duration;

pub(crate) use aviso::{AvisoCambio, ExtraRevision, Seguimiento};
pub(crate) use campo::partir_motivo;
pub(crate) use detalle::Borradores;
pub use foto::PaginaFoto;
pub(crate) use fuentes::de_donde;
pub(crate) use seleccion::Seleccion;

/// Espera antes de enseñar «Actualizando…»: una lectura más rápida (de la
/// caché del servidor) no hace parpadear la página.
const UMBRAL_ACTUALIZANDO: Duration = Duration::from_millis(150);

/// Tiempo mínimo a la vista de «Actualizando…» una vez que aparece: una
/// lectura que acaba justo después del umbral no lo hace parpadear.
const MINIMO_ACTUALIZANDO: Duration = Duration::from_millis(300);

/// Id del aviso de solo lectura: lo que no se puede usar lo cita como su
/// porqué (`aria-describedby`).
pub(crate) const ID_SOLO_LECTURA: &str = "ajustes-solo-lectura";

/// Vista que no pinta nada: la de las rutas hijas de un tema, que solo
/// eligen el elemento abierto (lo pinta la página del tema).
#[component]
pub fn SinVista() -> impl IntoView {}

/// Lo que se dice de un modelo comprobado a medias: cuánto cambia el panel
/// en él.
pub(crate) fn texto_modelo_parcial(m: &crate::validacion_real::ModeloParcial) -> String {
    t!(
        "ajustes-modelo-parcial",
        modelo = m.modelo.clone(),
        comprobadas = m.comprobadas,
        total = m.total
    )
}

/// El aviso de solo lectura (si el panel aún no escribe) o, si escribe solo
/// una parte por el modelo del router (`parcial`), dónde se cambia el resto.
pub(crate) fn introduccion(
    solo_lectura: bool,
    parcial: Option<&crate::validacion_real::ModeloParcial>,
    web_router: &str,
) -> impl IntoView + use<> {
    let aviso = solo_lectura.then(|| {
        view! {
            <p class="aviso estado-aviso" role="status" id=ID_SOLO_LECTURA>
                <IconoEstado estado=Estado::Aviso />
                <span>
                    {t!("ajustes-solo-lectura-aviso")} " "
                    <a href=crate::ui::router::RUTA_CONEXION>{t!("ajustes-solo-lectura-enlace")}</a>
                </span>
            </p>
        }
    });
    let web = web_router.to_owned();
    let parcial = parcial.filter(|_| !solo_lectura).map(|m| {
        view! {
            <p class="tema-parcial" id="ajustes-modelo-parcial">
                {t!("ajustes-parcial", modelo = m.modelo.clone())}
                " "
                {(!web.is_empty()).then(|| view! {
                    <a href=web target="_blank" rel="noopener noreferrer">{t!("casa-abrir-web-router")}</a>
                })}
            </p>
        }
    });
    view! { {aviso} {parcial} }
}

/// Componentes de Red local (los nombres de `ajustes::Componente::slug`,
/// que en el navegador no está).
pub(crate) const DISPOSITIVOS: &str = "dispositivos";
pub(crate) const RESERVAS: &str = "reservas";
/// Componente de Puertos (como [`DISPOSITIVOS`]).
pub(crate) const PUERTOS: &str = "puertos";
/// Componente de Seguridad (como [`DISPOSITIVOS`]): un enlace a
/// «Configuración del router», donde se cambia.
pub(crate) const CONTRASENA_ROUTER: &str = "contrasena_router";

/// El índice de la sección.
pub const RUTA_AJUSTES: &str = crate::ui::rutas::SETTINGS;

/// Id del título que recibe el foco cuando la página vuelve a leer el tema
/// (tras aplicar un cambio, las tarjetas se pintan de nuevo).
#[derive(Clone, Copy)]
pub(crate) struct Foco(pub RwSignal<Option<String>>);

/// Marco de la sección: la página de la ruta hija.
#[component]
pub fn SeccionAjustes() -> impl IntoView {
    view! { <Outlet /> }
}

fn nombre(t: Tema) -> String {
    traducir(&format!("ajustes-tema-{}", t.slug()), None)
}

/// Página no encontrada dentro del marco (404 en el servidor).
fn no_encontrada() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(r) = use_context::<leptos_axum::ResponseOptions>() {
        r.set_status(axum::http::StatusCode::NOT_FOUND);
    }
    view! {
        <header class="pagina-cabecera">
            <h1>{t!("comun-no-encontrada")}</h1>
        </header>
        <p>
            <a href=RUTA_AJUSTES>{t!("ajustes-volver")}</a>
        </p>
    }
}

/// Id del elemento de la dirección (`/settings/<tema>/<elemento>`), si la
/// hay.
fn elemento_de(ruta: &str) -> Option<String> {
    let mut partes = ruta.trim_end_matches('/').split('/').skip(3);
    partes
        .next()
        .filter(|e| !e.is_empty())
        .map(|e| crate::ui::rutas::elemento_de_url(e).to_owned())
}

/// `/settings/<tema>` y `/settings/<tema>/<elemento>`.
#[component]
pub fn PaginaTema() -> impl IntoView {
    let params = use_params_map();
    // El id del tema (`red_local`), no el de la dirección (`local-network`).
    let slug = Memo::new(move |_| {
        params.with(|p| {
            let url = p.get("tema").unwrap_or_default();
            crate::ui::rutas::tema_de_url(&url).map_or(url, |t| t.slug().to_owned())
        })
    });
    let existe = Memo::new(move |_| Tema::from_slug(&slug.get()).is_some());
    let ubicacion = use_location();
    let elemento = Memo::new(move |_| elemento_de(&ubicacion.pathname.get()));
    // «Volver a leer»: la próxima lectura no sale de la caché del servidor.
    let fresca = StoredValue::new(false);
    let datos = Resource::new(
        move || slug.get(),
        move |s| {
            let fresca = fresca.try_update_value(std::mem::take).unwrap_or(false);
            async move {
                match Tema::from_slug(&s) {
                    Some(_) => leer_tema(s, fresca).await.map(Some),
                    None => Ok(None),
                }
            }
        },
    );
    let foco = Foco(RwSignal::new(None));
    provide_context(foco);
    let lectura = Lectura::nueva();
    provide_context(lectura);
    let recargar = Callback::new(move |()| datos.refetch());
    let volver_a_leer = Callback::new(move |()| {
        fresca.set_value(true);
        recargar.run(());
    });
    // Lo marcado y el cambio en curso viven fuera de la lectura: sobreviven
    // a la relectura tras un cambio. Al cambiar de tema, nada marcado.
    let seleccion = Seleccion::nueva();
    provide_context(seleccion);
    let borradores = Borradores::nuevos();
    provide_context(borradores);
    provide_context(Seguimiento::nuevo(recargar, borradores, seleccion));
    Effect::new(move |anterior: Option<String>| {
        let ahora = slug.get();
        if anterior.is_some_and(|a| a != ahora) {
            seleccion.vaciar();
            borradores.vaciar();
        }
        ahora
    });
    // Mientras se lee otro tema (o el mismo tras un cambio), lo anterior se
    // ve atenuado (e inerte) y con «Actualizando…», si tarda más que el
    // umbral; el contenido nuevo, nunca.
    let pendiente = RwSignal::new(false);
    let actualizando = aviso_actualizando(pendiente);
    // Con la lectura nueva ya pintada, el foco al título pendiente.
    Effect::new(move |_| {
        if datos.with(|d| d.is_some())
            && let Some(id) = foco.0.get_untracked()
        {
            request_animation_frame(move || {
                piezas::enfocar(&id);
                foco.0.set(None);
            });
        }
    });
    move || {
        if !existe.get() {
            return no_encontrada().into_any();
        }
        view! {
            {cabecera(slug, lectura, pendiente, volver_a_leer)}
            <div class="tema-zona">
                // Siempre en la página (vacío si no carga) y fuera de la zona
                // ocupada (`aria-busy` aplaza sus avisos): el lector de
                // pantalla anuncia el texto una vez cada vez que aparece.
                <p class="tema-actualizando" role="status">
                    {move || actualizando.aviso.get().then(|| t!("ajustes-actualizando"))}
                </p>
                <div
                    class="tema-contenido"
                    aria-busy=move || actualizando.ocupado.get().then_some("true")
                    inert=move || actualizando.ocupado.get()
                >
                <Transition fallback=esqueleto set_pending=pendiente>
                {move || Suspend::new(async move {
                    match datos.await {
                        Ok(Some(p)) => {
                            let intro = introduccion(
                                p.solo_lectura,
                                p.modelo_parcial.as_ref(),
                                &p.web_router,
                            );
                            let nota = nota_tema::nota_tema(&p.tema);
                            view! {
                                {(p.tema == Tema::Wifi.slug()).then(|| view! { <crate::ui::casa::BotonCompartir /> })}
                                <ContenidoRejilla p volver_a_leer elemento />
                                {intro}
                                {nota}
                            }
                                .into_any()
                        }
                        Ok(None) => {
                            Lectura::falta();
                            ().into_any()
                        }
                        Err(e) => {
                            Lectura::falta();
                            view! {
                                <p class="aviso estado-error" role="alert">
                                    <IconoEstado estado=Estado::Error />
                                    <span>{texto_error(&e)}</span>
                                </p>
                            }
                                .into_any()
                        }
                    }
                })}
                </Transition>
                </div>
            </div>
            {move || (slug.get() == Tema::Sistema.slug()).then(|| view! { <copia::SeccionCopia /> <registro::SeccionRegistro /> })}
            <AvisoCambio />
            <Outlet />
        }
        .into_any()
    }
}

/// Estado de la lectura de un tema para la página.
#[derive(Clone, Copy)]
struct Actualizando {
    /// La lectura sigue pendiente pasado [`UMBRAL_ACTUALIZANDO`]: lo
    /// anterior va atenuado, `inert` y con `aria-busy`. Se quita en cuanto
    /// llega la lectura (el contenido nuevo nunca queda bloqueado, y el foco
    /// puede ir a él).
    ocupado: RwSignal<bool>,
    /// El texto «Actualizando…»: aparece con `ocupado` y, una vez a la
    /// vista, dura al menos [`MINIMO_ACTUALIZANDO`] para no parpadear.
    aviso: RwSignal<bool>,
}

/// Sigue `pendiente` (la lectura del tema) con el umbral y el mínimo de
/// [`Actualizando`]. Los temporizadores se cancelan al desmontarse la
/// página y no leen señales ya liberadas.
fn aviso_actualizando(pendiente: RwSignal<bool>) -> Actualizando {
    let ocupado = RwSignal::new(false);
    let aviso = RwSignal::new(false);
    let umbral: StoredValue<Option<TimeoutHandle>> = StoredValue::new(None);
    let minimo: StoredValue<Option<TimeoutHandle>> = StoredValue::new(None);
    let cancelar = move |t: StoredValue<Option<TimeoutHandle>>| {
        if let Some(Some(h)) = t.try_update_value(Option::take) {
            h.clear();
        }
    };
    let ocultar_tras_el_minimo = move || {
        minimo.try_update_value(|h| *h = None);
        if pendiente.try_get_untracked() == Some(false) {
            aviso.try_set(false);
        }
    };
    let mostrar = move || {
        umbral.try_update_value(|h| *h = None);
        if pendiente.try_get_untracked() != Some(true) {
            return;
        }
        ocupado.try_set(true);
        if aviso.try_get_untracked() == Some(true) {
            // Sigue a la vista desde la lectura anterior (dentro del mínimo).
            return;
        }
        aviso.try_set(true);
        if let Ok(h) = set_timeout_with_handle(ocultar_tras_el_minimo, MINIMO_ACTUALIZANDO) {
            minimo.try_update_value(|m| *m = Some(h));
        }
    };
    Effect::new(move |_| {
        if pendiente.get() {
            if !ocupado.get_untracked() {
                cancelar(umbral);
                if let Ok(h) = set_timeout_with_handle(mostrar, UMBRAL_ACTUALIZANDO) {
                    umbral.set_value(Some(h));
                }
            }
        } else {
            cancelar(umbral);
            ocupado.set(false);
            // El texto, dentro del mínimo, lo quita su temporizador.
            if minimo.with_value(Option::is_none) {
                aviso.set(false);
            }
        }
    });
    on_cleanup(move || {
        cancelar(umbral);
        cancelar(minimo);
    });
    Actualizando { ocupado, aviso }
}

#[cfg(test)]
mod tests {
    use super::elemento_de;

    #[test]
    fn el_elemento_sale_de_la_direccion() {
        assert_eq!(elemento_de("/settings/wifi"), None);
        assert_eq!(elemento_de("/settings/wifi/"), None);
        assert_eq!(
            elemento_de("/settings/wifi/network-5").as_deref(),
            Some("red-5")
        );
        assert_eq!(
            elemento_de("/settings/wifi/network-5/").as_deref(),
            Some("red-5")
        );
    }
}
