//! El recorrido: de internet al router y del router a la casa, dibujado. Lo
//! que falla se ve en su tramo, y por la fibra corre más o menos deprisa lo
//! que se está bajando.

use crate::t;
use crate::ui::estado::{EstadoVista, Via};
use leptos::prelude::*;

/// Dónde está el problema, si lo hay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Salud {
    Bien,
    /// No llega luz por la fibra.
    SinFibra,
    SinInternet,
    /// El router no contesta al panel.
    SinRouter,
}

impl Salud {
    pub(super) fn de(v: &EstadoVista) -> Salud {
        // O5 es la fibra funcionando; sin dato, no se culpa a la fibra.
        let sin_fibra = v
            .fibra
            .as_ref()
            .and_then(|f| f.estado)
            .is_some_and(|e| e != 5);
        match (v.router_ok, v.internet_up) {
            (false, _) => Salud::SinRouter,
            (true, true) => Salud::Bien,
            (true, false) if sin_fibra => Salud::SinFibra,
            (true, false) => Salud::SinInternet,
        }
    }
}

/// Cuánto se mueve: 0, casi nada; 3, mucho.
fn caudal(bps: Option<f64>) -> u8 {
    match bps.unwrap_or(0.0) {
        b if b < 60e3 => 0,
        b if b < 3e6 => 1,
        b if b < 30e6 => 2,
        _ => 3,
    }
}

#[component]
pub(super) fn Escena(vista: RwSignal<Option<EstadoVista>>) -> impl IntoView {
    let salud = Memo::new(move |_| vista.with(|v| v.as_ref().map(Salud::de)));
    let flujo = Memo::new(move |_| {
        vista.with(|v| {
            v.as_ref().map_or(0, |v| {
                caudal(v.bajada_bps.zip(v.subida_bps).map(|(b, s)| b + s))
            })
        })
    });
    let hay = move |vias: &'static [Via]| {
        Memo::new(move |_| {
            vista.with(|v| {
                v.as_ref()
                    .is_some_and(|v| v.hosts.iter().any(|h| vias.contains(&h.via)))
            })
        })
    };
    let wifi = hay(&[Via::Wifi24, Via::Wifi5, Via::Invitados]);
    let cable = hay(&[Via::Cable]);
    let clase = move || {
        let s = match salud.get() {
            Some(Salud::Bien) => "va",
            Some(Salud::SinFibra | Salud::SinInternet) => "sin-internet",
            Some(Salud::SinRouter) => "sin-router",
            None => "sin-saber",
        };
        format!("escena {s} caudal-{}", flujo.get())
    };
    view! {
        <svg class=clase viewBox="0 0 720 230" role="img" aria-label=t!("casa-escena")>
            // La fibra, del mundo al router.
            <g class="tramo tramo-fuera">
                <path class="cable-base" d="M112 128C176 196 214 196 276 162" />
                <path class="cable-luz" d="M112 128C176 196 214 196 276 162" />
                <path class="corte" d="M184 160l22 22M206 160l-22 22" />
            </g>
            // El cable y la wifi, del router a la casa.
            <g class="tramo tramo-casa">
                <path class="cable-base" class:nadie=move || !cable.get() d="M438 164C492 204 522 206 566 190" />
                <path class="cable-luz" class:nadie=move || !cable.get() d="M438 164C492 204 522 206 566 190" />
            </g>
            <g class="ondas" class:nadie=move || !wifi.get()>
                <path d="M462 118a34 34 0 0 0 0-44" />
                <path d="M482 134a60 60 0 0 0 0-76" />
                <path d="M502 150a86 86 0 0 0 0-108" />
            </g>
            <g class="mundo">
                <circle class="c2" cx="76" cy="92" r="52" />
                <path class="c1" d="M44 62c10-9 24-13 34-10 5 8-4 11-3 18 6 2 13-3 16 4 3 8-9 10-13 16-4 7 2 15-5 20-9 3-14-8-14-16-1-8-12-9-16-15-2-6-1-12 1-17zM100 60c8 2 16 10 20 18-1 8-9 7-12 3-4-6-10-13-8-21zM92 108c7-6 18-6 23-1-3 11-12 21-22 25-6-6-8-18-1-24z" />
                <path class="brillo" d="M38 72a42 42 0 0 1 26-22" />
            </g>
            <g class="router">
                <path class="c3" d="M292 48a7 7 0 0 1 14-2l11 92h-14zM428 48a7 7 0 0 0-14-2l-11 92h14z" />
                <circle class="punta" cx="299" cy="46" r="8.5" />
                <circle class="punta" cx="421" cy="46" r="8.5" />
                <path class="c1" d="M298 126h124l30 26H268z" />
                <path class="c2 rejilla" d="M320 135h80M312 143h96" />
                <path class="frente" d="M268 152h184v18a15 15 0 0 1-15 15H283a15 15 0 0 1-15-15z" />
                <circle class="luz" cx="290" cy="169" r="5.5" />
                <circle class="luz luz-2" cx="308" cy="169" r="5.5" />
                <path class="c3" d="M366 161h15v15h-15zM386 161h15v15h-15zM406 161h15v15h-15zM426 161h15v15h-15z" />
            </g>
            <g class="casa">
                <path class="c2" d="M664 60h16v30h-16z" />
                <path class="tejado" d="M622 34l74 62a6 6 0 0 1-8 9l-66-55-66 55a6 6 0 0 1-8-9z" />
                <path class="c1" d="M622 58l56 47v78a10 10 0 0 1-10 10h-92a10 10 0 0 1-10-10v-78z" />
                <path class="ventana" d="M584 122h26v26h-26zM634 122h26v26h-26z" />
                <path class="c3" d="M611 193v-28a11 11 0 0 1 22 0v28z" />
            </g>
        </svg>
    }
}
