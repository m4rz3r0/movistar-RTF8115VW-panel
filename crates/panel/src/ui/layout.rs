//! Marco de las páginas con sesión: las cinco secciones y el contenido. En
//! el móvil van abajo, al alcance del pulgar; en el PC, a la izquierda. Lo
//! que no es de cada día cuelga de Ajustes ([`super::indice`]).

use crate::ajustes_router::{CADUCIDAD_LECTURAS, contar_mejoras};
use crate::t;
use crate::ui::rutas;
use leptos::prelude::*;
use leptos_router::{components::Outlet, hooks::use_location};

/// ¿`ruta` está en la sección de `prefijo`? Lo está la propia `prefijo` y
/// cualquier ruta que siga con `/` (`/router` y `/router/connection`, pero no
/// `/routerx`).
pub fn seccion_activa(prefijo: &str, ruta: &str) -> bool {
    ruta.strip_prefix(prefijo)
        .is_some_and(|resto| resto.is_empty() || resto.starts_with('/'))
}

/// Los iconos de trazo del marco y del índice de Ajustes.
#[derive(Clone, Copy)]
pub(crate) enum Icono {
    Casa,
    Wifi,
    Puerta,
    Graficas,
    Ajustes,
    Mundo,
    Escudo,
    Telefono,
    Mejoras,
    Reloj,
    Foto,
    Bloques,
    Router,
    Persona,
}

impl Icono {
    fn trazado(self) -> &'static str {
        match self {
            Icono::Casa => {
                "M3.5 11 12 4l8.5 7M6 9.5V19a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1V9.5M10 20v-5h4v5"
            }
            Icono::Wifi => {
                "M3 9.5a13 13 0 0 1 18 0M6.3 13a8.2 8.2 0 0 1 11.4 0M9.5 16.3a3.6 3.6 0 0 1 5 0M12 19.5h.01"
            }
            Icono::Puerta => "M6 21V4a1 1 0 0 1 1-1h7v18M14 5l5 1.5V21h-5M3 21h18M10.5 12v1",
            Icono::Graficas => "M3 13h4l3-8 4 14 3-6h4",
            Icono::Ajustes => "M4 7h9M17 7h3M4 17h3M11 17h9M15 4.5v5M9 14.5v5",
            Icono::Mundo => {
                "M12 3a9 9 0 1 1 0 18 9 9 0 0 1 0-18zM3 12h18M12 3c5 5 5 13 0 18M12 3c-5 5-5 13 0 18"
            }
            Icono::Escudo => {
                "M12 3l7.5 3v5.5c0 4.5-3 7.800-7.5 9.5-4.5-1.700-7.5-5-7.5-9.5V6zM9 12l2.2 2.2L15.2 10"
            }
            Icono::Telefono => {
                "M6 3.5h3l1.5 4.5-2 1.5a12 12 0 0 0 6 6l1.5-2 4.5 1.5v3a2 2 0 0 1-2.2 2A17 17 0 0 1 4 5.700 2 2 0 0 1 6 3.5z"
            }
            Icono::Mejoras => "M12 3a9 9 0 1 1 0 18 9 9 0 0 1 0-18zM12 16.5v-9M8 11.5l4-4 4 4",
            Icono::Reloj => "M12 3a9 9 0 1 1 0 18 9 9 0 0 1 0-18zM12 7v5l3.5 2",
            Icono::Foto => {
                "M4 7.5h3.5L9 5h6l1.5 2.5H20a1 1 0 0 1 1 1V18a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V8.5a1 1 0 0 1 1-1zM12 9.5a3.5 3.5 0 1 1 0 7 3.5 3.5 0 0 1 0-7z"
            }
            Icono::Bloques => {
                "M4 4h6.5v6.5H4zM13.5 4H20v6.5h-6.5zM4 13.5h6.5V20H4zM13.5 13.5H20V20h-6.5z"
            }
            Icono::Router => {
                "M4 14h16v5H4zM7.5 16.5h.01M10.5 16.5h.01M6 14 5 7M18 14l1-7M9 10a4.5 4.5 0 0 1 6 0"
            }
            Icono::Persona => {
                "M12 4a4 4 0 1 1 0 8 4 4 0 0 1 0-8zM4.5 20.5c.7-3.700 3.700-6 7.5-6s6.800 2.3 7.5 6"
            }
        }
    }

    pub(crate) fn ver(self) -> impl IntoView {
        view! {
            <svg class="trazo" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
                <path d=self.trazado() />
            </svg>
        }
    }
}

/// Pide al marco que vuelva a contar lo que muestra la barra lateral (el
/// contador de Mejoras): el seguimiento de los cambios (Ajustes y Mejoras)
/// incrementa la señal al terminar uno, aplicado o deshecho.
#[derive(Clone, Copy)]
pub struct RecargaMarco(pub RwSignal<u32>);

/// La cuenta de pasos pendientes que enseña el marco, ya en el navegador:
/// `None` mientras nadie la ha dado; `Some(None)` si no se pudo leer nada.
/// La escriben el contador, con su consulta, y la página Mejoras, con el
/// total de su lectura.
#[derive(Clone, Copy)]
pub struct CuentaMejoras(pub RwSignal<Option<Option<u32>>>);

/// ¿`ruta` es la página Mejoras, que da la cuenta con su propia lectura?
fn en_mejoras(ruta: &str) -> bool {
    seccion_activa(rutas::IMPROVEMENTS, ruta)
}

/// La píldora del contador: nada sin pasos pendientes o sin lectura.
fn pildora(n: Option<u32>) -> Option<impl IntoView + use<>> {
    n.filter(|n| *n > 0).map(|n| {
        view! {
            <span class="cuenta" role="img" aria-label=t!("comun-nav-mejoras-pendientes", n = n)>
                {n}
            </span>
        }
    })
}

/// El contador de pasos pendientes de Mejoras, en su entrada del menú. Hace
/// su propia consulta, que no bloquea ni espera al nombre de usuario, al
/// cargar el marco (salvo en `/improvements`, donde la página da el total)
/// y con [`RecargaMarco`]. Al cambiar de página solo se repite si la cuenta
/// tiene más de [`CADUCIDAD_LECTURAS`] (la caché de lecturas del servidor),
/// para no multiplicar las lecturas del router. Sin nada pendiente, o si no
/// se pudo leer nada, no sale.
#[component]
pub(crate) fn ContadorMejoras() -> impl IntoView {
    let ruta = use_location().pathname;
    let recarga = expect_context::<RecargaMarco>().0;
    let valor = expect_context::<CuentaMejoras>().0;
    // La cuenta caducada se vuelve a pedir en el siguiente cambio de página.
    let caducada = StoredValue::new(false);
    let generacion = StoredValue::new(0u32);
    let vuelta = RwSignal::new(0u32);
    Effect::new(move |anterior: Option<String>| {
        let r = ruta.get();
        if anterior.is_some_and(|a| a != r) && !en_mejoras(&r) && caducada.get_value() {
            caducada.set_value(false);
            vuelta.update(|n| *n += 1);
        }
        r
    });
    let cuenta = Resource::new(
        move || (recarga.get(), vuelta.get()),
        move |_| {
            let pedir = !en_mejoras(&ruta.get_untracked());
            async move {
                if pedir {
                    Some(contar_mejoras().await.ok().flatten())
                } else {
                    None
                }
            }
        },
    );
    Effect::new(move |_| {
        if let Some(Some(n)) = cuenta.get() {
            valor.set(Some(n));
        }
    });
    // Cada cuenta nueva (de la consulta o de la página) vale lo que la caché.
    Effect::new(move |_| {
        if valor.get().is_none() {
            return;
        }
        caducada.set_value(false);
        let g = generacion.get_value().wrapping_add(1);
        generacion.set_value(g);
        set_timeout(
            move || {
                if generacion.try_get_value() == Some(g) {
                    caducada.try_set_value(true);
                }
            },
            CADUCIDAD_LECTURAS,
        );
    });
    view! {
        <Transition fallback=|| ()>
            {move || Suspend::new(async move {
                // En el servidor y al hidratar, la de la consulta; después,
                // la última que se dio.
                let inicial = cuenta.await.flatten();
                move || pildora(valor.get().unwrap_or(inicial))
            })}
        </Transition>
    }
}

/// Las cinco secciones: a dónde llevan, su icono y su nombre.
const SECCIONES: [(&str, Icono, &str); 5] = [
    ("/", Icono::Casa, "comun-nav-casa"),
    ("/settings/wifi", Icono::Wifi, "comun-nav-wifi"),
    ("/settings/ports", Icono::Puerta, "comun-nav-puertos"),
    (rutas::STATUS, Icono::Graficas, "comun-nav-graficas"),
    (rutas::SETTINGS, Icono::Ajustes, "comun-nav-ajustes"),
];

/// La sección de la página `ruta`. Lo que no es de las otras cuatro cuelga
/// de Ajustes.
fn seccion(ruta: &str) -> &'static str {
    SECCIONES[1..4]
        .iter()
        .map(|(href, ..)| *href)
        .find(|p| seccion_activa(p, ruta))
        .unwrap_or(if ruta == "/" { "/" } else { rutas::SETTINGS })
}

/// Marco común: las cinco secciones (abajo en el móvil, a la izquierda en
/// el PC) y el contenido de la ruta hija.
#[component]
pub fn Layout() -> impl IntoView {
    provide_context(RecargaMarco(RwSignal::new(0)));
    provide_context(CuentaMejoras(RwSignal::new(None)));
    let ruta = use_location().pathname;
    let actual = Memo::new(move |_| ruta.with(|r| seccion(r)));
    let enlaces = SECCIONES
        .into_iter()
        .map(|(href, icono, clave)| {
            view! {
                <a href=href aria-current=move || (actual.get() == href).then_some("page")>
                    {icono.ver()}
                    <span>{crate::ui::i18n::traducir(clave, None)}</span>
                </a>
            }
        })
        .collect_view();
    view! {
        <a class="saltar" href="#contenido">
            {t!("comun-saltar")}
        </a>
        <div class="marco">
            <header class="barra">
                <a class="marca" href="/" aria-label=t!("comun-marca-inicio", marca = crate::ui::modelo::marca())>
                    <img class="marca-logo" src="/icono.svg" alt="" width="44" height="44" />
                    <span class="marca-nombre">{crate::ui::modelo::marca()}</span>
                </a>
                <nav class="nav" aria-label=t!("comun-nav-principal")>{enlaces}</nav>
            </header>
            <main class="contenido" id="contenido" tabindex="-1">
                <Outlet />
            </main>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::seccion_activa;

    #[test]
    fn seccion_activa_por_prefijo() {
        assert!(seccion_activa("/router", "/router/connection"));
        assert!(seccion_activa("/router", "/router"));
        assert!(!seccion_activa("/router", "/routerx"));
        assert!(!seccion_activa("/history", "/"));
    }
}
