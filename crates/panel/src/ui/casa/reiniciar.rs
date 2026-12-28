//! Reiniciar el router: qué va a pasar, un botón y el seguimiento hasta que
//! vuelve. Donde el panel aún no lo hace (un modelo sin comprobar), lo dice y
//! lleva a la web del router.

use super::hoja::Hoja;
use crate::t;
use crate::ui::estado::EstadoVista;
use crate::ui::explorador::{
    EstadoDeCambio, Peticion, confirmar_cambio, estado_cambio, preparar_cambio,
};
use crate::ui::texto_error;
use leptos::{prelude::*, task::spawn_local};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
enum Fase {
    Preguntar,
    Pidiendo,
    /// En marcha desde hace estos segundos.
    Volviendo,
    Hecho,
    Mal(String),
}

/// Lo que suele tardar en volver con internet: solo para la barra.
const SUELE_TARDAR_S: u32 = 180;

#[component]
pub(super) fn Reiniciar(
    vista: RwSignal<Option<EstadoVista>>,
    #[prop(into)] al_cerrar: Callback<()>,
) -> impl IntoView {
    let fase = RwSignal::new(Fase::Preguntar);
    let segundos = RwSignal::new(0u32);
    let puede = vista.with_untracked(|v| v.as_ref().is_some_and(|v| v.puede_reiniciar));
    let web =
        vista.with_untracked(|v| v.as_ref().map(|v| v.web_router.clone()).unwrap_or_default());

    let empezar = move |_| {
        fase.set(Fase::Pidiendo);
        spawn_local(async move {
            let peticion = Peticion {
                funcion: "cbReboot".into(),
                instancia: None,
                valores: Vec::new(),
                borrar: false,
            };
            let id = async {
                let p = preparar_cambio(peticion).await?;
                confirmar_cambio(p.token, p.palabra).await
            }
            .await;
            match id {
                Ok(id) => {
                    fase.try_set(Fase::Volviendo);
                    seguir(id, fase, segundos);
                }
                Err(e) => {
                    fase.try_set(Fase::Mal(texto_error(&e)));
                }
            }
        });
    };

    let web = StoredValue::new(web);
    let cuerpo = move || {
        match fase.get() {
        Fase::Preguntar if !puede => view! {
            <p>{t!("casa-reiniciar-sin-comprobar")}</p>
            <a class="b-pri" href=web.get_value() target="_blank" rel="noopener noreferrer">
                {t!("casa-abrir-web-router")}
            </a>
        }
        .into_any(),
        Fase::Preguntar => view! {
            <p>{t!("casa-reiniciar-texto")}</p>
            <button type="button" class="b-pri" on:click=empezar>{t!("casa-reiniciar-si")}</button>
        }
        .into_any(),
        Fase::Pidiendo => view! { <p role="status">{t!("casa-reiniciar-pidiendo")}</p> }.into_any(),
        Fase::Volviendo => view! {
            <p role="status">{t!("casa-reiniciar-volviendo")}</p>
            <progress max=SUELE_TARDAR_S prop:value=move || segundos.get().min(SUELE_TARDAR_S - 6)></progress>
            <p class="hoja-nota">{move || t!("casa-reiniciar-lleva", s = segundos.get())}</p>
        }
        .into_any(),
        Fase::Hecho => view! { <p class="hoja-bien" role="status">{t!("casa-reiniciar-hecho")}</p> }.into_any(),
        Fase::Mal(m) => view! {
            <p class="hoja-mal" role="alert">{m}</p>
            <button type="button" class="b-sec" on:click=move |_| fase.set(Fase::Preguntar)>
                {t!("casa-otra-vez")}
            </button>
        }
        .into_any(),
    }
    };
    view! {
        <Hoja titulo=t!("casa-reiniciar") al_cerrar>{cuerpo}</Hoja>
    }
}

/// Pregunta por el cambio `id` cada 2 s hasta que termina. Un fallo de red
/// no lo da por perdido: quien mira puede estar en la wifi que se apaga.
fn seguir(id: i64, fase: RwSignal<Fase>, segundos: RwSignal<u32>) {
    set_timeout(
        move || {
            if fase.try_get_untracked() != Some(Fase::Volviendo) {
                return;
            }
            segundos.try_update(|s| *s += 2);
            spawn_local(async move {
                match estado_cambio(id).await {
                    Ok(c) if c.estado == EstadoDeCambio::Aplicado => {
                        fase.try_set(Fase::Hecho);
                    }
                    Ok(c) if c.estado.final_() => {
                        let m = c.error.or(c.nota).unwrap_or_else(|| c.estado.etiqueta());
                        fase.try_set(Fase::Mal(m));
                    }
                    _ => seguir(id, fase, segundos),
                }
            });
        },
        Duration::from_secs(2),
    );
}
