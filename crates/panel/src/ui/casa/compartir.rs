//! Pasar la wifi: el QR para el móvil de la visita, la contraseña para
//! copiarla y, si el router deja, el camino para cambiarla.

use super::hoja::{Hoja, copiar};
use super::qr::Qr;
use crate::ajustes_router::{WifiParaPasar, leer_wifi_para_pasar};
use crate::t;
use crate::ui::secreto::Secreto;
use crate::ui::{rutas, texto_error};
use ajustes::{Tema, ValorLegible};
use leptos::prelude::*;
use leptos_router::components::A;

/// Una red encendida que se puede compartir.
#[derive(Clone, Debug, PartialEq)]
struct Red {
    id: String,
    nombre: String,
    clave: Option<String>,
    abierta: bool,
    oculta: bool,
    /// Dónde se cambia, si el panel no puede: la web del router.
    fuera: Option<String>,
}

/// `\ ; , : "` llevan delante una barra dentro de «WIFI:…».
fn escapar(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        if matches!(c, '\\' | ';' | ',' | ':' | '"') {
            s.push('\\');
        }
        s.push(c);
    }
    s
}

impl Red {
    /// Lo que entienden las cámaras de Android y de iPhone.
    fn para_el_qr(&self) -> Option<String> {
        let oculta = if self.oculta { "H:true;" } else { "" };
        let nombre = escapar(&self.nombre);
        if self.abierta {
            return Some(format!("WIFI:T:nopass;S:{nombre};{oculta};"));
        }
        let clave = escapar(self.clave.as_deref()?);
        Some(format!("WIFI:T:WPA;S:{nombre};P:{clave};{oculta};"))
    }
}

/// Las redes encendidas, en el orden en que se ofrecen.
fn redes(p: &WifiParaPasar) -> Vec<Red> {
    p.redes
        .iter()
        .filter_map(|(id, a)| {
            let campo = |c: &str| a.campos.iter().find(|x| x.id == c);
            let texto = |c: &str| match &campo(c)?.valor {
                ValorLegible::Texto(t) => Some(t.clone()),
                _ => None,
            };
            let si = |c: &str| {
                matches!(
                    campo(c).map(|c| &c.valor),
                    Some(ValorLegible::Booleano(true))
                )
            };
            si("activa").then(|| Red {
                id: id.clone(),
                nombre: texto("nombre").unwrap_or_default(),
                clave: campo("contrasena").and_then(|c| c.valor_secreto.clone()),
                abierta: matches!(
                    campo("seguridad").map(|c| &c.valor),
                    Some(ValorLegible::Opcion(o)) if o.starts_with("abierta") || o == "owe"
                ),
                oculta: !si("visible"),
                fuera: (!crate::validacion_real::escribible(a))
                    .then(|| p.web_router.clone())
                    .filter(|w| !w.is_empty()),
            })
        })
        .collect()
}

#[component]
pub(super) fn Compartir(#[prop(into)] al_cerrar: Callback<()>) -> impl IntoView {
    let datos = LocalResource::new(leer_wifi_para_pasar);
    let elegida = RwSignal::new(0usize);
    let cuerpo = move || {
        let Some(r) = datos.get() else {
            return view! { <div class="qr qr-espera" aria-busy="true"></div> }.into_any();
        };
        let lista = match &r {
            Ok(p) => redes(p),
            Err(e) => {
                return view! { <p class="hoja-mal" role="alert">{texto_error(e)}</p> }.into_any();
            }
        };
        if lista.is_empty() {
            return view! {
                <p>{t!("casa-wifi-apagada")}</p>
                <A href=rutas::tema(Tema::Wifi) attr:class="b-pri">{t!("casa-wifi-ir")}</A>
            }
            .into_any();
        }
        let selector = (lista.len() > 1).then(|| {
            let botones = lista
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    view! {
                        <button
                            type="button"
                            aria-pressed=move || (elegida.get() == i).to_string()
                            on:click=move |_| elegida.set(i)
                        >
                            {r.nombre.clone()}
                        </button>
                    }
                })
                .collect_view();
            view! { <div class="segmentos" role="group" aria-label=t!("casa-wifi-cual")>{botones}</div> }
        });
        let lista = StoredValue::new(lista);
        view! {
            {selector}
            {move || lista.with_value(|l| l.get(elegida.get()).cloned()).map(red)}
        }
        .into_any()
    };
    view! {
        <Hoja titulo=t!("casa-wifi-titulo") al_cerrar>
            <div class="compartir">{cuerpo}</div>
        </Hoja>
    }
}

/// El botón de la página de la wifi que abre la hoja.
#[component]
pub(crate) fn BotonCompartir() -> impl IntoView {
    let abierta = RwSignal::new(false);
    view! {
        <button type="button" class="b-pri tema-compartir" on:click=move |_| abierta.set(true)>
            {t!("casa-wifi-titulo")}
        </button>
        {move || abierta.get().then(|| view! { <Compartir al_cerrar=move |()| abierta.set(false) /> })}
    }
}

fn red(r: Red) -> impl IntoView {
    let qr = r.para_el_qr().and_then(|t| Qr::de(&t)).map(|q| {
        let n = q.lado() + 8;
        view! {
            <svg
                class="qr"
                viewBox=format!("-4 -4 {n} {n}")
                role="img"
                aria-label=t!("casa-wifi-qr", red = r.nombre.clone())
                shape-rendering="crispEdges"
            >
                <path d=q.trazado() />
            </svg>
            <p class="compartir-pista">{t!("casa-wifi-pista")}</p>
        }
    });
    let copiado = RwSignal::new(false);
    let clave = r.clave.clone().map(|c| {
        let valor = RwSignal::new(c.clone());
        view! {
            <div class="compartir-clave">
                <Secreto valor nombre=t!("casa-wifi-clave") />
                <button type="button" class="b-sec" on:click=move |_| copiar(&c, copiado)>
                    {move || if copiado.get() { t!("casa-copiado") } else { t!("casa-copiar") }}
                </button>
            </div>
        }
    });
    let sin_clave =
        (r.clave.is_none() && !r.abierta).then(|| view! { <p>{t!("casa-wifi-sin-leer")}</p> });
    view! {
        {qr}
        <p class="compartir-red">{r.nombre.clone()}</p>
        {clave}
        {sin_clave}
        {match r.fuera {
            Some(web) => view! {
                <a class="b-txt" href=web target="_blank" rel="noopener noreferrer">{t!("casa-wifi-cambiar-web")}</a>
            }
            .into_any(),
            None => view! {
                <A href=rutas::elemento(Tema::Wifi, &r.id) attr:class="b-txt">{t!("casa-wifi-cambiar")}</A>
            }
            .into_any(),
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Una contraseña con signos no puede romper el código.
    #[test]
    fn el_qr_escapa_los_signos() {
        let r = Red {
            id: String::new(),
            nombre: "Casa; 2".into(),
            clave: Some(r#"a:b\c"d,e"#.into()),
            abierta: false,
            oculta: true,
            fuera: None,
        };
        assert_eq!(
            r.para_el_qr().unwrap(),
            r#"WIFI:T:WPA;S:Casa\; 2;P:a\:b\\c\"d\,e;H:true;;"#
        );
    }
}
