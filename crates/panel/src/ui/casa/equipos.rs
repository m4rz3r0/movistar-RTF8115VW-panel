//! Quién está en casa: la lista de dispositivos y la hoja de cada uno, donde
//! se le pone nombre y dibujo.

use super::dibujos::Dibujo;
use super::hoja::{Copiable, Hoja};
use crate::dispositivos::{MAX_NOMBRE, Tipo, guardar_dispositivo};
use crate::t;
use crate::ui::charts::formato_duracion;
use crate::ui::estado::{EstadoVista, HostVista, Via};
use crate::ui::i18n::traducir;
use crate::ui::{rutas, texto_error};
use ajustes::Tema;
use leptos::{ev::SubmitEvent, prelude::*, task::spawn_local};
use leptos_router::components::A;

/// El nombre que se enseña: el puesto a mano, el que da el dispositivo o qué
/// parece ser.
pub(super) fn nombre(h: &HostVista) -> String {
    match (h.nombre.trim(), h.tipo) {
        ("", Tipo::Otro) => t!("casa-equipo-sin-nombre"),
        ("", t) => nombre_tipo(t),
        (n, _) => n.to_owned(),
    }
}

fn nombre_tipo(t: Tipo) -> String {
    traducir(&format!("casa-tipo-{}", t.codigo()), None)
}

fn via(v: Via) -> String {
    match v {
        Via::Ninguna => t!("casa-via-ninguna"),
        Via::Cable => t!("casa-via-cable"),
        Via::Wifi24 => t!("casa-via-wifi24"),
        Via::Wifi5 => t!("casa-via-wifi5"),
        Via::Invitados => t!("casa-via-invitados"),
    }
}

/// De 1 (floja) a 3 (buena), por la potencia con la que lo oye el router.
fn cobertura(rssi: i32) -> u8 {
    match rssi {
        r if r >= -65 => 3,
        r if r >= -75 => 2,
        _ => 1,
    }
}

fn texto_cobertura(rssi: i32) -> String {
    match cobertura(rssi) {
        3 => t!("casa-senal-buena"),
        2 => t!("casa-senal-justa"),
        _ => t!("casa-senal-floja"),
    }
}

/// Lo que va bajo el nombre: por dónde está conectado o cuándo se fue.
fn detalle(h: &HostVista, ahora: i64) -> String {
    if h.activo {
        return match h.rssi {
            Some(r) if cobertura(r) == 1 => format!("{} · {}", via(h.via), texto_cobertura(r)),
            _ => via(h.via),
        };
    }
    match h.visto {
        Some(v) if ahora - v >= 60 => t!("casa-visto-hace", t = formato_duracion(ahora - v)),
        _ => t!("casa-via-ninguna"),
    }
}

/// Barras de la señal de la wifi, o la clavija del cable.
fn senal(h: &HostVista) -> impl IntoView + use<> {
    match (h.via, h.rssi) {
        (Via::Cable, _) => Some(
            view! {
                <svg class="senal" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
                    <path class="senal-cable" d="M8 3v5M16 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4" />
                </svg>
            }
            .into_any(),
        ),
        (_, Some(r)) => {
            let n = cobertura(r);
            Some(
                view! {
                    <svg class=format!("senal senal-{n}") viewBox="0 0 24 24" aria-hidden="true" focusable="false">
                        <circle cx="12" cy="18.5" r="1.8" />
                        <path d="M8.2 14.3a5.4 5.4 0 0 1 7.6 0" />
                        <path d="M4.8 10.4a10.2 10.2 0 0 1 14.4 0" />
                    </svg>
                }
                .into_any(),
            )
        }
        _ => None,
    }
}

/// Un dispositivo de la lista: toda la fila abre su hoja.
fn fila(h: &HostVista, ahora: i64, abrir: Callback<String>) -> impl IntoView + use<> {
    let mac = h.mac.clone();
    view! {
        <li>
            <button type="button" class="equipo" class:fuera=!h.activo on:click=move |_| abrir.run(mac.clone())>
                <Dibujo tipo=h.tipo apagado=!h.activo />
                <span class="equipo-texto">
                    <span class="equipo-nombre">
                        {nombre(h)}
                        {h.nuevo.then(|| view! { <span class="equipo-nuevo">{t!("casa-nuevo")}</span> })}
                    </span>
                    <span class="equipo-via">{detalle(h, ahora)}</span>
                </span>
                {senal(h)}
            </button>
        </li>
    }
}

/// Los conectados, primero los nuevos y luego por nombre; los que no están,
/// plegados.
#[component]
pub(super) fn Equipos(
    vista: RwSignal<Option<EstadoVista>>,
    #[prop(into)] abrir: Callback<String>,
) -> impl IntoView {
    let hosts = Memo::new(move |_| {
        vista.with(|v| {
            let mut l = v.as_ref().map(|v| v.hosts.clone()).unwrap_or_default();
            l.sort_by_cached_key(|h| (!h.nuevo, nombre(h).to_lowercase(), h.mac.clone()));
            l
        })
    });
    let ahora = move || vista.with(|v| v.as_ref().map_or(0, |v| v.ahora));
    let dentro = move || {
        let ahora = ahora();
        hosts.with(|l| {
            l.iter()
                .filter(|h| h.activo)
                .map(|h| fila(h, ahora, abrir))
                .collect_view()
        })
    };
    let cuantos =
        move |activo: bool| hosts.with(|l| l.iter().filter(|h| h.activo == activo).count());
    let fuera = move || {
        let ahora = ahora();
        hosts.with(|l| {
            let mut l: Vec<&HostVista> = l.iter().filter(|h| !h.activo).collect();
            l.sort_by_key(|h| std::cmp::Reverse(h.visto));
            l.into_iter().map(|h| fila(h, ahora, abrir)).collect_view()
        })
    };
    let sin_leer = move || vista.with(|v| v.as_ref().is_some_and(|v| v.lentos_at.is_none()));
    view! {
        <section class="equipos" aria-labelledby="equipos-titulo">
            <h2 id="equipos-titulo">
                {move || {
                    if sin_leer() {
                        t!("casa-equipos-leyendo")
                    } else if !vista.with(|v| v.as_ref().is_some_and(|v| v.router_ok)) {
                        t!("casa-equipos-estaban", n = cuantos(true))
                    } else { t!("casa-equipos", n = cuantos(true)) }
                }}
            </h2>
            <ul class="equipos-lista">{dentro}</ul>
            <details class="equipos-fuera" hidden=move || cuantos(false) == 0>
                <summary>{move || t!("casa-equipos-fuera", n = cuantos(false))}</summary>
                <ul class="equipos-lista">{fuera}</ul>
            </details>
        </section>
    }
}

/// La hoja del dispositivo `h`: su nombre y su dibujo se cambian aquí mismo.
#[component]
pub(super) fn HojaEquipo(
    h: HostVista,
    puede_fijar: bool,
    #[prop(into)] al_cerrar: Callback<()>,
    #[prop(into)] guardado: Callback<()>,
) -> impl IntoView {
    let antes = (
        if h.puesto {
            h.nombre.clone()
        } else {
            String::new()
        },
        h.tipo,
    );
    let valor = RwSignal::new(antes.0.clone());
    let tipo = RwSignal::new(h.tipo);
    let eligiendo = RwSignal::new(false);
    let guardando = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let inicial = StoredValue::new(antes);
    let cambiado = Memo::new(move |_| {
        inicial.with_value(|(n, t)| valor.with(|v| v.trim() != n) || tipo.get() != *t)
    });
    let mac = StoredValue::new(h.mac.clone());
    let enviar = move || {
        if guardando.get_untracked() {
            return;
        }
        guardando.set(true);
        error.set(None);
        let (mac, n, t) = (mac.get_value(), valor.get_untracked(), tipo.get_untracked());
        spawn_local(async move {
            match guardar_dispositivo(mac, n.clone(), t).await {
                Ok(()) => {
                    inicial.try_set_value((n.trim().to_owned(), t));
                    guardado.run(());
                    al_cerrar.run(());
                }
                Err(e) => {
                    error.try_set(Some(texto_error(&e)));
                }
            }
            guardando.try_set(false);
        });
    };
    let guardar = move |ev: SubmitEvent| {
        ev.prevent_default();
        if cambiado.get_untracked() {
            enviar();
        }
    };
    // Guardarlo tal cual le quita la marca de nuevo.
    let conocido = move |_| enviar();
    let titulo = {
        let h = h.clone();
        Signal::derive(move || {
            let n = valor.with(|v| v.trim().to_owned());
            if n.is_empty() {
                let del_router = if h.puesto { &h.del_router } else { &h.nombre };
                nombre(&HostVista {
                    nombre: del_router.clone(),
                    tipo: tipo.get(),
                    ..h.clone()
                })
            } else {
                n
            }
        })
    };
    let propio = if h.puesto {
        h.del_router.clone()
    } else {
        h.nombre.clone()
    };
    let pista = if propio.trim().is_empty() {
        t!("casa-equipo-pista")
    } else {
        propio
    };
    let tipos = move || {
        eligiendo.get().then(|| {
            let botones = Tipo::TODOS
                .into_iter()
                .map(|t| {
                    view! {
                        <button
                            type="button"
                            aria-pressed=move || (tipo.get() == t).to_string()
                            on:click=move |_| {
                                tipo.set(t);
                                eligiendo.set(false);
                            }
                        >
                            <Dibujo tipo=t />
                            <span>{nombre_tipo(t)}</span>
                        </button>
                    }
                })
                .collect_view();
            view! { <div class="tipos" role="group" aria-label=t!("casa-equipo-dibujo")>{botones}</div> }
        })
    };
    let datos = {
        let conexion = match h.rssi {
            Some(r) if h.activo => {
                format!("{} · {}", via(h.via), texto_cobertura(r).to_lowercase())
            }
            _ => via(h.via),
        };
        view! {
            <dl class="equipo-datos">
                <div><dt>{t!("casa-equipo-conexion")}</dt><dd>{conexion}</dd></div>
                <div>
                    <dt>{t!("casa-equipo-ip")}</dt>
                    <dd>
                        <Copiable texto=h.ip.clone() />
                        {h.fijo.then(|| view! { <span class="equipo-fija">{t!("casa-equipo-fija")}</span> })}
                    </dd>
                </div>
                <div><dt>{t!("casa-equipo-mac")}</dt><dd><Copiable texto=h.mac.clone() /></dd></div>
            </dl>
        }
    };
    let abrir_puerto = format!("{}?ip={}", rutas::elemento(Tema::Puertos, "reglas"), h.ip);
    let mas = rutas::elemento(Tema::RedLocal, &h.mac.to_lowercase().replace(':', "-"));
    view! {
        <Hoja titulo al_cerrar>
            <form class="equipo-form" on:submit=guardar>
                <button
                    type="button"
                    class="equipo-dibujo"
                    aria-label=t!("casa-equipo-dibujo")
                    aria-expanded=move || eligiendo.get().to_string()
                    on:click=move |_| eligiendo.update(|e| *e = !*e)
                >
                    {move || view! { <Dibujo tipo=tipo.get() /> }}
                </button>
                <input
                    type="text"
                    class="equipo-nombre-campo"
                    aria-label=t!("casa-equipo-nombre")
                    placeholder=pista
                    maxlength=MAX_NOMBRE
                    autocomplete="off"
                    enterkeyhint="done"
                    prop:value=move || valor.get()
                    on:input=move |ev| valor.set(event_target_value(&ev))
                />
                <button type="submit" class="b-pri" disabled=move || !cambiado.get() || guardando.get()>
                    {t!("casa-guardar")}
                </button>
            </form>
            {tipos}
            <p class="hoja-mal" role="alert">{move || error.get()}</p>
            {h.nuevo.then(|| view! {
                <div class="equipo-aviso">
                    <p>{t!("casa-equipo-nuevo")} " " {t!("casa-equipo-no")}</p>
                    <button type="button" class="b-sec" on:click=conocido>{t!("casa-equipo-lo-conozco")}</button>
                </div>
            })}
            {datos}
            <div class="hoja-pie">
                <A href=abrir_puerto attr:class="b-sec">{t!("casa-abrir-puerto")}</A>
                {puede_fijar.then(|| view! { <A href=mas attr:class="b-sec">{if h.fijo { t!("casa-equipo-mas") } else { t!("casa-equipo-fijar") }}</A> })}
            </div>
        </Hoja>
    }
}
