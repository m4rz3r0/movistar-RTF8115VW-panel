//! La portada (`/`): si la casa va bien, quién está conectado y lo de cada
//! día a un toque (pasar la wifi, abrir un puerto, mirar por qué va lento y
//! reiniciar).
//!
//! Se refresca sola cada 10 s con la pestaña a la vista. El contenido se
//! crea una vez, con el dato ya llegado, y sigue por señales: al refrescar no
//! se mueve nada ni se cierra lo abierto.

mod compartir;
mod dia;
mod dibujos;
mod equipos;
mod escena;
mod hoja;
mod lento;
mod qr;
mod reiniciar;

use crate::t;
use crate::ui::charts::{formato_bps, formato_duracion, formato_hora};
use crate::ui::estado::{EstadoVista, estado_actual, refresco_periodico};
use crate::ui::{es_error_de_sesion, rutas, texto_error};
use ajustes::Tema;
pub(crate) use compartir::BotonCompartir;
use compartir::Compartir;
use dia::Dia;
use equipos::{Equipos, HojaEquipo};
use escena::{Escena, Salud};
use lento::Lento;
use leptos::prelude::*;
use leptos_router::components::A;
use reiniciar::Reiniciar;

/// Lo que está abierto encima de la portada.
#[derive(Clone, Debug, PartialEq)]
enum Abierta {
    Nada,
    Wifi,
    Lento,
    Reiniciar,
    /// La MAC del dispositivo.
    Equipo(String),
}

#[component]
pub fn PaginaCasa() -> impl IntoView {
    let (tick, set_tick) = signal(0u64);
    let estado = Resource::new(move || tick.get(), |_| estado_actual());
    refresco_periodico(set_tick);
    // El contenido se crea con el valor ya en la mano, no con el recurso
    // «listo»: Leptos avisa un instante antes de que se pueda leer, y en ese
    // hueco la portada salía a veces del servidor sin datos.
    let contenido = move || {
        Suspend::new(leptos::reactive::computed::ScopedFuture::new_untracked(
            async move {
                let inicial = estado.await;
                view! { <Contenido estado inicial set_tick /> }
            },
        ))
    };
    view! {
        <Transition fallback=|| view! { <div class="casa casa-espera" aria-busy="true"><h1>{t!("comun-cargando")}</h1></div> }>
            {contenido}
        </Transition>
    }
    .into_any()
}

/// La frase de la portada y la que la explica.
fn frase(v: &EstadoVista) -> (&'static str, String, String) {
    if v.sin_configurar {
        return (
            "ojo",
            t!("casa-sin-configurar"),
            t!("casa-sin-configurar-que"),
        );
    }
    if v.at.is_none() {
        return match &v.error {
            Some(e) => ("mal", t!("casa-sin-router"), e.clone()),
            None => ("neutro", t!("casa-primera"), t!("casa-primera-que")),
        };
    }
    match Salud::de(v) {
        Salud::SinRouter => ("mal", t!("casa-sin-router"), t!("casa-sin-router-que")),
        Salud::SinFibra => ("mal", t!("casa-sin-internet"), t!("casa-sin-fibra-que")),
        Salud::SinInternet => (
            "mal",
            t!("casa-sin-internet"),
            match v.caida_desde {
                Some(d) => t!(
                    "casa-sin-internet-desde",
                    t = formato_duracion((v.ahora - d).max(0))
                ),
                None => t!("casa-sin-internet-que"),
            },
        ),
        Salud::Bien => {
            let desde = v.conexion_desde.or(v.encendido_desde).unwrap_or(v.ahora);
            (
                "bien",
                t!("casa-bien"),
                t!(
                    "casa-bien-que",
                    t = formato_duracion((v.ahora - desde).max(0))
                ),
            )
        }
    }
}

#[component]
fn Contenido(
    estado: Resource<Result<EstadoVista, ServerFnError>>,
    /// Lo que respondió la primera vez.
    inicial: Result<EstadoVista, ServerFnError>,
    set_tick: WriteSignal<u64>,
) -> impl IntoView {
    // Señales con lo que llegó y un efecto que las mueve: en el servidor no
    // corre, y lo pintado no depende de cuándo avise el recurso. Si una
    // petición falla se conserva lo último que se supo.
    let que_falla = |e: &ServerFnError| (texto_error(e), es_error_de_sesion(e));
    let fallo = RwSignal::new(inicial.as_ref().err().map(que_falla));
    let vista = RwSignal::new(inicial.ok());
    Effect::new(move |_| match estado.get() {
        Some(Ok(v)) => {
            vista.set(Some(v));
            fallo.set(None);
        }
        Some(Err(e)) => fallo.set(Some(que_falla(&e))),
        None => {}
    });
    let abierta = RwSignal::new(Abierta::Nada);
    let cerrar = Callback::new(move |()| abierta.set(Abierta::Nada));

    // Sin contacto con el panel no se sabe cómo está la casa: no se afirma lo
    // de antes como si fuera de ahora.
    let dicho = Memo::new(move |_| match fallo.get() {
        Some((_, true)) => Some(("ojo", t!("casa-sesion"), t!("casa-sesion-que"))),
        Some((e, false)) => Some((
            "ojo",
            t!("casa-sin-panel"),
            vista.with(|v| {
                v.as_ref().and_then(|v| v.at).map_or(e, |at| {
                    t!("casa-sin-panel-que", hora = formato_hora(at, false))
                })
            }),
        )),
        None => vista.with(|v| v.as_ref().map(frase)),
    });
    let cabecera = move || {
        dicho.get().map(|(tono, titulo, que)| {
            view! {
                <h1 class=format!("casa-frase {tono}")>{titulo}</h1>
                <p class="casa-que">{que}</p>
            }
        })
    };
    let con_datos = Memo::new(move |_| vista.with(|v| v.as_ref().is_some_and(|v| v.at.is_some())));
    let sin_configurar =
        Memo::new(move |_| vista.with(|v| v.as_ref().is_some_and(|v| v.sin_configurar)));
    let trafico = move |f: fn(&EstadoVista) -> Option<f64>| {
        vista.with(|v| {
            v.as_ref()
                .and_then(f)
                .map_or_else(|| "…".to_owned(), formato_bps)
        })
    };
    let al_dia = Memo::new(move |_| {
        fallo.with(Option::is_none) && vista.with(|v| v.as_ref().is_some_and(|v| v.router_ok))
    });
    let avisos = move || {
        vista.with(|v| {
            v.as_ref().map(|v| {
                v.avisos
                    .iter()
                    .filter(|a| a.nivel == crate::ui::estado::Nivel::Aviso)
                    .map(|a| view! { <p class="casa-aviso">{a.texto.clone()}</p> })
                    .collect_view()
            })
        })
    };

    view! {
        <div class="casa" class:de-antes=move || !al_dia.get()>
            <header class="casa-cabeza">{cabecera}</header>
            {move || fallo.get().is_some_and(|(_, sesion)| sesion).then(|| view! {
                <a href="/login?next=%2F" class="b-pri casa-conectar">{t!("login-entrar")}</a>
            })}
            {move || sin_configurar.get().then(|| view! {
                <A href=rutas::ROUTER_CONNECTION attr:class="b-pri casa-conectar">{t!("casa-conectar")}</A>
            })}
            {move || con_datos.get().then(|| view! {
                <div class="casa-escena">
                    <Escena vista />
                    <A href=rutas::STATUS attr:class="casa-trafico" {..} class:nada=move || !al_dia.get() attr:aria-label=t!("casa-trafico")>
                        <span class="baja">{move || trafico(|v| v.bajada_bps)}</span>
                        <span class="sube">{move || trafico(|v| v.subida_bps)}</span>
                    </A>
                </div>
                {avisos}
                <div class="casa-acciones">
                    <button type="button" on:click=move |_| abierta.set(Abierta::Wifi)>
                        {trazo("M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h2v2h-2zM18 14h2v2h-2zM16 16h2v2h-2zM14 18h2v2h-2zM18 18h2v2h-2z")}
                        <span>{t!("casa-wifi-titulo")}</span>
                    </button>
                    <A href=rutas::elemento(Tema::Puertos, "reglas")>
                        {trazo("M6 21V4a1 1 0 0 1 1-1h7v18M14 5l5 1.500V21h-5M3 21h18M10.5 12v1")}
                        <span>{t!("casa-abrir-puerto")}</span>
                    </A>
                    <button type="button" on:click=move |_| abierta.set(Abierta::Lento)>
                        {trazo("M4 17a8.5 8.5 0 1 1 16 0M12 15l4-5M12 15h.01")}
                        <span>{t!("casa-lento")}</span>
                    </button>
                    <button type="button" on:click=move |_| abierta.set(Abierta::Reiniciar)>
                        {trazo("M12 3v8M6.5 6.500a8 8 0 1 0 11 0")}
                        <span>{t!("casa-reiniciar")}</span>
                    </button>
                </div>
                <Dia vista />
                <Equipos vista abrir=move |mac| abierta.set(Abierta::Equipo(mac)) />
            })}
            {move || match abierta.get() {
                Abierta::Nada => ().into_any(),
                Abierta::Wifi => view! { <Compartir al_cerrar=cerrar /> }.into_any(),
                Abierta::Lento => view! {
                    <Lento vista al_cerrar=cerrar reiniciar=move |()| abierta.set(Abierta::Reiniciar) />
                }
                .into_any(),
                Abierta::Reiniciar => view! { <Reiniciar vista al_cerrar=cerrar /> }.into_any(),
                Abierta::Equipo(mac) => vista
                    .with_untracked(|v| {
                        let v = v.as_ref()?;
                        Some((v.hosts.iter().find(|h| h.mac == mac).cloned()?, v.puede_fijar))
                    })
                    .map(|(h, puede_fijar)| view! {
                        <HojaEquipo h puede_fijar al_cerrar=cerrar guardado=move |()| set_tick.update(|t| *t += 1) />
                    })
                    .into_any(),
            }}
        </div>
    }
}

/// Icono de trazo de las acciones.
fn trazo(d: &'static str) -> impl IntoView {
    view! {
        <svg class="trazo" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
            <path d=d />
        </svg>
    }
}
