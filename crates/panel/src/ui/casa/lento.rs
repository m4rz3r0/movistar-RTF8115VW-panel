//! «¿Va lento?»: mide lo que hay entre este dispositivo y la casa, mira lo
//! que el panel sabe del router y dice en una frase dónde está el problema.
//! No mide la velocidad de la línea: haría falta un servidor de fuera.

use super::escena::Salud;
use super::hoja::Hoja;
use crate::t;
use crate::ui::charts::{formato_bps, formato_decimal, formato_duracion};
use crate::ui::estado::{CorteVista, EstadoVista, Rango, cortes, series};
use crate::ui::{Estado, IconoEstado};
use leptos::{prelude::*, task::spawn_local};

/// Lo que se descarga para medir. En una wifi buena, menos de un segundo.
const BYTES: u32 = 4_000_000;
const PINGS: usize = 7;

/// Lo medido entre este dispositivo y el panel.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Medida {
    /// Mediana de lo que tarda en contestar, en ms.
    ms: f64,
    bps: f64,
}

/// Una línea del resultado.
#[derive(Clone, Debug, PartialEq)]
struct Punto {
    estado: Estado,
    que: String,
    cuanto: String,
}

/// Qué se le dice a quien pregunta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Veredicto {
    SinFibra,
    SinInternet,
    Wifi,
    Ocupado,
    Cortes,
    Fibra,
    Router,
    Bien,
}

/// Cuándo la conexión de este dispositivo con la casa es mala.
const WIFI_LENTA_BPS: f64 = 30e6;
const WIFI_LENTA_MS: f64 = 80.0;
/// Luz recibida por debajo de la cual la fibra falla (el estándar da −28).
const FIBRA_FLOJA_DBM: f32 = -27.0;
const RAM_LLENA_PCT: f32 = 93.0;
const MUCHOS_CORTES: usize = 3;

/// El primer problema, de lo que más se nota a lo que menos.
fn veredicto(m: Option<Medida>, v: &EstadoVista, cortes: usize, pico: f64) -> Veredicto {
    let baja = v.bajada_bps.unwrap_or(0.0);
    if Salud::de(v) == Salud::SinFibra {
        Veredicto::SinFibra
    } else if !v.router_ok || !v.internet_up {
        Veredicto::SinInternet
    } else if m.is_none_or(|m| m.bps < WIFI_LENTA_BPS || m.ms > WIFI_LENTA_MS) {
        Veredicto::Wifi
    } else if pico > 0.0 && baja > 20e6 && baja > pico * 0.7 {
        Veredicto::Ocupado
    } else if cortes >= MUCHOS_CORTES {
        Veredicto::Cortes
    } else if v
        .fibra
        .as_ref()
        .and_then(|f| f.rx_dbm)
        .is_some_and(|x| x < FIBRA_FLOJA_DBM)
    {
        Veredicto::Fibra
    } else if v.ram_pct > RAM_LLENA_PCT {
        Veredicto::Router
    } else {
        Veredicto::Bien
    }
}

impl Veredicto {
    fn textos(self) -> (String, String) {
        match self {
            Veredicto::SinFibra => (t!("casa-lento-sin-fibra"), t!("casa-sin-fibra-que")),
            Veredicto::SinInternet => (
                t!("casa-lento-sin-internet"),
                t!("casa-lento-sin-internet-que"),
            ),
            Veredicto::Wifi => (t!("casa-lento-wifi"), t!("casa-lento-wifi-que")),
            Veredicto::Ocupado => (t!("casa-lento-ocupado"), t!("casa-lento-ocupado-que")),
            Veredicto::Cortes => (t!("casa-lento-cortes"), t!("casa-lento-cortes-que")),
            Veredicto::Fibra => (t!("casa-lento-fibra"), t!("casa-lento-fibra-que")),
            Veredicto::Router => (t!("casa-lento-router"), t!("casa-lento-router-que")),
            Veredicto::Bien => (t!("casa-lento-bien"), t!("casa-lento-bien-que")),
        }
    }
}

/// Las líneas del resultado, en el orden del recorrido.
fn puntos(m: Option<Medida>, v: &EstadoVista, cortes: usize) -> Vec<Punto> {
    let punto = |bien: bool, que: String, cuanto: String| Punto {
        estado: if bien { Estado::Ok } else { Estado::Aviso },
        que,
        cuanto,
    };
    let mut l = vec![
        match m {
            Some(m) => punto(
                m.bps >= WIFI_LENTA_BPS && m.ms <= WIFI_LENTA_MS,
                t!("casa-lento-p-aqui"),
                format!("{} · {} ms", formato_bps(m.bps), formato_decimal(m.ms, 0)),
            ),
            None => punto(false, t!("casa-lento-p-aqui"), t!("casa-lento-p-no")),
        },
        punto(
            v.router_ok && v.ram_pct <= RAM_LLENA_PCT,
            t!("casa-lento-p-router"),
            v.encendido_desde
                .map(|d| {
                    t!(
                        "casa-router-lleva",
                        t = formato_duracion(v.medido_hasta - d)
                    )
                })
                .unwrap_or_default(),
        ),
        punto(
            v.internet_up && cortes < MUCHOS_CORTES,
            t!("casa-lento-p-cortes"),
            t!("casa-lento-p-cortes-n", n = cortes),
        ),
    ];
    if let Some(x) = v.fibra.as_ref().and_then(|f| f.rx_dbm) {
        l.insert(
            2,
            punto(
                x >= FIBRA_FLOJA_DBM,
                t!("casa-lento-p-fibra"),
                format!("{} dBm", formato_decimal(f64::from(x), 1)),
            ),
        );
    }
    if let Some(b) = v.bajada_bps {
        l.push(punto(true, t!("casa-lento-p-uso"), formato_bps(b)));
    }
    l
}

/// Baja `n` octetos del panel; lo que tarda, en ms.
async fn bajar(n: u32) -> Option<f64> {
    use leptos::wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let reloj = || window().performance().map(|p| p.now());
    let antes = reloj()?;
    let r = JsFuture::from(window().fetch_with_str(&format!("/measure?n={n}")))
        .await
        .ok()?
        .dyn_into::<leptos::web_sys::Response>()
        .ok()?;
    if !r.ok() || r.redirected() {
        return None;
    }
    JsFuture::from(r.array_buffer().ok()?).await.ok()?;
    Some((reloj()? - antes).max(0.1))
}

async fn medir() -> Option<Medida> {
    // La primera abre la conexión: no cuenta.
    bajar(1).await?;
    let mut ms = Vec::with_capacity(PINGS);
    for _ in 0..PINGS {
        ms.push(bajar(1).await?);
    }
    ms.sort_by(f64::total_cmp);
    let ms = ms[PINGS / 2];
    let t = bajar(BYTES).await?;
    Some(Medida {
        ms,
        bps: f64::from(BYTES) * 8.0 / ((t - ms).max(1.0) / 1000.0),
    })
}

type Resultado = (Veredicto, Vec<Punto>);

#[component]
pub(super) fn Lento(
    vista: RwSignal<Option<EstadoVista>>,
    #[prop(into)] al_cerrar: Callback<()>,
    #[prop(into)] reiniciar: Callback<()>,
) -> impl IntoView {
    let resultado = RwSignal::new(None::<Resultado>);
    let empezar = move || {
        resultado.set(None);
        spawn_local(async move {
            let m = medir().await;
            let cuantos = cortes(Rango::Dia)
                .await
                .map_or(0, |c: Vec<CorteVista>| c.len());
            let pico = series(Rango::Semana).await.map_or(0.0, |s| {
                s.iter().filter_map(|s| s.rx_bps).fold(0.0, f64::max)
            });
            let r = vista
                .try_get_untracked()
                .flatten()
                .map(|v| (veredicto(m, &v, cuantos, pico), puntos(m, &v, cuantos)));
            resultado.try_set(r);
        });
    };
    Effect::new(move |_| empezar());
    let cuerpo = move || match resultado.get() {
        None => view! {
            <div class="midiendo" role="status">
                <span class="midiendo-onda" aria-hidden="true"></span>
                <p>{t!("casa-lento-midiendo")}</p>
            </div>
        }
        .into_any(),
        Some((v, puntos)) => {
            let (titulo, que) = v.textos();
            let lista = puntos
                .into_iter()
                .map(|p| {
                    view! {
                        <li>
                            <IconoEstado estado=p.estado />
                            <span>{p.que}</span>
                            <span class="lento-cuanto">{p.cuanto}</span>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <div class="lento" role="status">
                    <p class="lento-titulo">{titulo}</p>
                    <p>{que}</p>
                </div>
                <ul class="lento-puntos">{lista}</ul>
                <div class="hoja-pie">
                    {matches!(v, Veredicto::Router | Veredicto::SinInternet).then(|| view! {
                        <button type="button" class="b-pri" on:click=move |_| reiniciar.run(())>
                            {t!("casa-reiniciar")}
                        </button>
                    })}
                    <button type="button" class="b-sec" on:click=move |_| empezar()>
                        {t!("casa-otra-vez")}
                    </button>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <Hoja titulo=t!("casa-lento") al_cerrar>{cuerpo}</Hoja>
    }
}
