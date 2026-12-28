//! Las últimas 24 horas de internet: una línea con sus cortes y la frase que
//! los cuenta.

use crate::t;
use crate::ui::charts::{formato_duracion, formato_hora};
use crate::ui::estado::{CorteVista, EstadoVista, Rango, cortes};
use crate::ui::rutas;
use leptos::prelude::*;
use leptos_router::components::A;

const DIA_S: i64 = 24 * 3600;
/// Lo que ocupa como poco un corte, para que se vea (de 1440).
const MINIMO: i64 = 10;

/// Dónde empieza y cuánto ocupa el corte `c` en la línea del día que acaba en
/// `ahora`, en minutos.
fn tramo(c: &CorteVista, ahora: i64) -> (i64, i64) {
    let inicio = ahora - DIA_S;
    let desde = (c.desde.max(inicio) - inicio) / 60;
    let hasta = (c.hasta.unwrap_or(ahora).min(ahora) - inicio) / 60;
    let ancho = (hasta - desde).max(MINIMO);
    (desde.min(1440 - ancho).max(0), ancho)
}

fn frase(l: &[CorteVista], ahora: i64) -> String {
    match l {
        [] => t!("casa-dia-nada"),
        [c] => t!(
            "casa-dia-uno",
            hora = formato_hora(c.desde, false),
            t = formato_duracion((c.hasta.unwrap_or(ahora) - c.desde).max(0))
        ),
        _ => {
            let total: i64 = l.iter().map(|c| c.hasta.unwrap_or(ahora) - c.desde).sum();
            t!(
                "casa-dia-varios",
                n = l.len(),
                t = formato_duracion(total.max(0))
            )
        }
    }
}

#[component]
pub(super) fn Dia(vista: RwSignal<Option<EstadoVista>>) -> impl IntoView {
    let abierto = Memo::new(move |_| vista.with(|v| v.as_ref().and_then(|v| v.caida_desde)));
    // Se pide ya en el navegador, y otra vez cuando empieza o acaba un corte.
    // No con un `LocalResource`: leído dentro del `Transition` de la portada,
    // a veces hacía que el servidor la mandase vacía.
    let datos = RwSignal::new(None::<Vec<CorteVista>>);
    Effect::new(move |_| {
        abierto.track();
        leptos::task::spawn_local(async move {
            if let Ok(l) = cortes(Rango::Dia).await {
                datos.try_set(Some(l));
            }
        });
    });
    let ahora = move || vista.with_untracked(|v| v.as_ref().map_or(0, |v| v.ahora));
    move || {
        let l = datos.get();
        let ahora = ahora();
        let marcas = l
            .iter()
            .flatten()
            .map(|c| {
                let (x, ancho) = tramo(c, ahora);
                view! { <rect class="dia-corte" x=x width=ancho height="12" /> }
            })
            .collect_view();
        view! {
            <A href=rutas::STATUS attr:class="dia">
                <svg viewBox="0 0 1440 12" preserveAspectRatio="none" aria-hidden="true" focusable="false">
                    <rect class="dia-bien" width="1440" height="12" />
                    {marcas}
                </svg>
                <span class="dia-frase">{l.map(|l| frase(&l, ahora))}</span>
            </A>
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::charts::CausaCorte;

    #[test]
    fn el_corte_cae_en_su_sitio() {
        let ahora = 1_000_000;
        let c = |desde: i64, hasta: Option<i64>| CorteVista {
            desde,
            hasta,
            causa: CausaCorte::SinInternet,
        };
        assert_eq!(
            tramo(&c(ahora - 7200, Some(ahora - 3600)), ahora),
            (1320, 60)
        );
        // Empezó ayer: solo lo de hoy.
        assert_eq!(
            tramo(&c(ahora - 2 * DIA_S, Some(ahora - DIA_S + 1200)), ahora),
            (0, 20)
        );
        // Uno de segundos, ahora mismo: se ve y no se sale.
        assert_eq!(tramo(&c(ahora - 5, None), ahora), (1430, 10));
    }
}
