//! Aplicación Leptos: documento HTML y rutas de la interfaz.

use crate::t;
use crate::ui::{
    ajustes_router::{PaginaFoto, PaginaTema, SeccionAjustes, SinVista},
    casa::PaginaCasa,
    charts::{provide_zona, zona_inicial},
    estado::PaginaEstado,
    explorador::{Explorador, InicioExplorador, PaginaArea, PaginaFuncion},
    historial::PaginaHistorial,
    i18n::{idioma_inicial, provide_idioma},
    indice::Indice,
    instalar::PaginaInstalar,
    layout::Layout,
    login::PaginaLogin,
    mejoras::PaginaMejoras,
    modelo::{marca, modelo_inicial, provide_modelo},
    panel_ajustes::PaginaPanel,
    router::{InicioRouter, PaginaConexion, SeccionRouter},
    tema::{provide_tema, tema_inicial},
    vista::{provide_vista, vista_inicial},
};
use leptos::prelude::*;
use leptos_meta::{HashedStylesheet, Link, MetaTags, Title, provide_meta_context};
use leptos_router::{
    ParamSegment, StaticSegment,
    components::{ParentRoute, Route, Router, Routes},
};

/// Documento HTML que envuelve la aplicación en el servidor.
///
/// Fija la CSP de la página con el nonce que Leptos pone en sus scripts en
/// línea (carga de la hidratación y datos serializados) y, para que el
/// navegador los lea al hidratar, el idioma (`<html lang>`), la zona horaria
/// (`data-zona`), el modo de visualización (`data-vista`), el tema
/// (`data-tema`) y el modelo del router (`data-modelo`) del usuario. Con el
/// tema en el HTML, la página llega con sus colores, sin destello.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    #[cfg(feature = "ssr")]
    csp_con_nonce();
    let idioma = idioma_inicial();
    // La misma zona para el atributo y para toda la página.
    let zona = zona_inicial();
    provide_zona(zona);
    let vista = vista_inicial();
    let tema = tema_inicial();
    let modelo = modelo_inicial();
    provide_modelo(modelo.clone());
    view! {
        <!DOCTYPE html>
        <html
            lang=idioma.codigo()
            data-zona=zona.codigo()
            data-vista=vista.codigo()
            data-tema=tema.codigo()
            data-modelo=modelo
        >
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover" />
                <meta name="color-scheme" content="dark light" />
                // La barra del móvil, del color de la página.
                <meta name="theme-color" content="#000000" media="(prefers-color-scheme: dark)" />
                <meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)" />
                <link rel="manifest" href="/manifest.webmanifest" crossorigin="use-credentials" />
                <link rel="icon" href="/icono.svg" r#type="image/svg+xml" />
                <AutoReload options=options.clone() />
                <HashedStylesheet options=options.clone() id="leptos" />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[cfg(feature = "ssr")]
fn csp_con_nonce() {
    use axum::http::{HeaderValue, header};
    use leptos::nonce::use_nonce;
    use leptos_axum::ResponseOptions;

    let (Some(nonce), Some(resp)) = (use_nonce(), use_context::<ResponseOptions>()) else {
        return;
    };
    if let Ok(value) = HeaderValue::from_str(&crate::security::csp(Some(&nonce))) {
        resp.insert_header(header::CONTENT_SECURITY_POLICY, value);
    }
}

/// Raíz de la interfaz.
#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_idioma(idioma_inicial());
    provide_zona(zona_inicial());
    provide_vista(vista_inicial());
    provide_tema(tema_inicial());
    provide_modelo(modelo_inicial());
    // «Router · RTF8316VW» o, sin modelo leído, «Router».
    let titulo = match modelo_inicial() {
        Some(m) => format!("Router · {m}"),
        None => marca(),
    };
    // `<Redirect>` en el servidor: 302 con `Location` (`/router`,
    // `/settings`).
    #[cfg(feature = "ssr")]
    leptos_router::components::provide_server_redirect(leptos_axum::redirect);
    view! {
        // Las fuentes de títulos y texto, antes de que las pida la hoja.
        <Link rel="preload" href="/fonts/inter-var.woff2" as_="font" type_="font/woff2" crossorigin="anonymous" />
        <Link rel="preload" href="/fonts/chakra-petch-600.woff2" as_="font" type_="font/woff2" crossorigin="anonymous" />
        <Title text=titulo />
        <Router>
            <Routes fallback=NoEncontrada>
                <Route path=StaticSegment("login") view=PaginaLogin />
                <Route path=StaticSegment("setup") view=PaginaInstalar />
                <ParentRoute path=StaticSegment("") view=Layout>
                    <Route path=StaticSegment("") view=PaginaCasa />
                    <Route path=StaticSegment("status") view=PaginaEstado />
                    <ParentRoute path=StaticSegment("settings") view=SeccionAjustes>
                        <Route path=StaticSegment("") view=Indice />
                        // Antes que los temas: no es uno de ellos.
                        <Route path=StaticSegment("baseline") view=PaginaFoto />
                        // El tema y, en la rejilla, el elemento abierto
                        // (`/settings/wifi/network-5`): la misma página, que no se
                        // vuelve a montar al abrir o cerrar un detalle.
                        <ParentRoute path=ParamSegment("tema") view=PaginaTema>
                            <Route path=StaticSegment("") view=SinVista />
                            <Route path=ParamSegment("elemento") view=SinVista />
                        </ParentRoute>
                    </ParentRoute>
                    <Route path=StaticSegment("improvements") view=PaginaMejoras />
                    <Route path=StaticSegment("history") view=PaginaHistorial />
                    <Route path=StaticSegment("panel") view=PaginaPanel />
                    <ParentRoute path=StaticSegment("router") view=SeccionRouter>
                        <Route path=StaticSegment("") view=InicioRouter />
                        <Route path=StaticSegment("connection") view=PaginaConexion />
                    </ParentRoute>
                    <ParentRoute path=StaticSegment("explorer") view=Explorador>
                        <Route path=StaticSegment("") view=InicioExplorador />
                        <Route path=ParamSegment("area") view=PaginaArea />
                        <Route
                            path=(ParamSegment("area"), ParamSegment("funcion"))
                            view=PaginaFuncion
                        />
                    </ParentRoute>
                </ParentRoute>
            </Routes>
        </Router>
    }
}

/// Página para rutas que no existen.
#[component]
fn NoEncontrada() -> impl IntoView {
    view! {
        <main class="acceso">
            <section class="acceso-tarjeta">
                <h1>{t!("comun-no-encontrada")}</h1>
                <p>
                    <a href="/">{t!("comun-volver-al-estado")}</a>
                </p>
            </section>
        </main>
    }
}
