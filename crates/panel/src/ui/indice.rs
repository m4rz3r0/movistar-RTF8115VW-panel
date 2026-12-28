//! `/settings`: todo lo que no es de cada día, en una lista corta: los temas
//! del router, su cuidado (mejoras, historial) y el propio panel.

use crate::auth::{Logout, quien_soy};
use crate::t;
use crate::ui::i18n::{SelectorIdioma, traducir};
use crate::ui::layout::{ContadorMejoras, Icono};
use crate::ui::rutas;
use ajustes::Tema;
use leptos::prelude::*;
use leptos_router::{components::A, hooks::use_navigate};

fn entrada(
    href: String,
    icono: Icono,
    titulo: String,
    detalle: String,
    extra: Option<AnyView>,
) -> impl IntoView {
    view! {
        <li>
            <A href=href attr:class="indice-entrada">
                {icono.ver()}
                <span class="indice-texto">
                    <span class="indice-titulo">{titulo}</span>
                    <span class="indice-detalle">{detalle}</span>
                </span>
                {extra}
            </A>
        </li>
    }
}

/// El enlace de vuelta a este índice.
pub(crate) fn volver() -> impl IntoView {
    view! {
        <A href=rutas::SETTINGS attr:class="volver" attr:aria-label=t!("comun-nav-ajustes")>
            <svg class="trazo" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
                <path d="M15 5l-7 7 7 7" />
            </svg>
        </A>
    }
}

/// La cabecera de una página que cuelga de este índice.
#[component]
pub(crate) fn Cabecera(
    #[prop(into)] titulo: String,
    #[prop(optional, into)] id: Option<String>,
) -> impl IntoView {
    view! {
        <header class="tema-cabecera">
            {volver()}
            <h1 id=id tabindex="-1">{titulo}</h1>
        </header>
    }
}

#[component]
pub fn Indice() -> impl IntoView {
    let tema = |t: Tema, icono: Icono| {
        entrada(
            rutas::tema(t),
            icono,
            traducir(&format!("ajustes-tema-{}", t.slug()), None),
            traducir(&format!("indice-{}", t.slug()), None),
            None,
        )
    };
    let usuario = OnceResource::new_blocking(quien_soy());
    let salir = ServerAction::<Logout>::new();
    let navigate = use_navigate();
    Effect::new(move |_| {
        if let Some(Ok(())) = salir.value().get() {
            navigate("/login", Default::default());
        }
    });
    view! {
        <header class="pagina-cabecera"><h1>{t!("comun-nav-ajustes")}</h1></header>
        <div class="indice">
            <section aria-labelledby="indice-router">
                <h2 id="indice-router">{t!("indice-router")}</h2>
                <ul>
                    {tema(Tema::Internet, Icono::Mundo)}
                    {tema(Tema::RedLocal, Icono::Casa)}
                    {tema(Tema::Seguridad, Icono::Escudo)}
                    {tema(Tema::Telefono, Icono::Telefono)}
                    {tema(Tema::Sistema, Icono::Ajustes)}
                </ul>
            </section>
            <section aria-labelledby="indice-cuidar">
                <h2 id="indice-cuidar">{t!("indice-cuidar")}</h2>
                <ul>
                    {entrada(
                        rutas::IMPROVEMENTS.into(),
                        Icono::Mejoras,
                        t!("comun-nav-mejoras"),
                        t!("indice-mejoras"),
                        Some(view! { <ContadorMejoras /> }.into_any()),
                    )}
                    {entrada(rutas::HISTORY.into(), Icono::Reloj, t!("comun-nav-historial"), t!("indice-historial"), None)}
                    {entrada(rutas::BASELINE.into(), Icono::Foto, t!("indice-partida"), t!("indice-partida-que"), None)}
                    {entrada(rutas::EXPLORER.into(), Icono::Bloques, t!("comun-nav-biblioteca"), t!("indice-biblioteca"), None)}
                </ul>
            </section>
            <section aria-labelledby="indice-panel">
                <h2 id="indice-panel">{t!("indice-panel")}</h2>
                <ul>
                    {entrada(rutas::ROUTER_CONNECTION.into(), Icono::Router, t!("indice-conexion"), t!("indice-conexion-que"), None)}
                    {entrada(rutas::PANEL.into(), Icono::Persona, t!("indice-usuario"), t!("indice-usuario-que"), None)}
                </ul>
                <div class="indice-sesion">
                    <SelectorIdioma />
                    <button
                        class="b-sec"
                        type="button"
                        disabled=move || salir.pending().get()
                        on:click=move |_| {
                            salir.dispatch(Logout {});
                        }
                    >
                        <Suspense fallback=|| t!("comun-salir")>
                            {move || Suspend::new(async move {
                                match usuario.await {
                                    Ok(u) => t!("indice-salir", usuario = u),
                                    Err(_) => t!("comun-salir"),
                                }
                            })}
                        </Suspense>
                    </button>
                </div>
            </section>
        </div>
    }
}
