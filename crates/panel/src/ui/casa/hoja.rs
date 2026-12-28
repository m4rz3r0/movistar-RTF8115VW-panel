//! La hoja: un `<dialog>` que en el móvil sube desde abajo, al alcance del
//! pulgar, y en el PC sale en el centro. Se cierra con la ✕, con Esc, con
//! «Atrás» de Android (que el navegador trata como Esc) o tocando fuera.

use crate::t;
use leptos::{ev, html, prelude::*};

#[component]
pub(super) fn Hoja(
    #[prop(into)] titulo: Signal<String>,
    #[prop(into)] al_cerrar: Callback<()>,
    children: Children,
) -> impl IntoView {
    let dlg = NodeRef::<html::Dialog>::new();
    let quien_abrio = StoredValue::new_local(None::<leptos::web_sys::HtmlElement>);
    Effect::new(move |_| {
        use leptos::wasm_bindgen::JsCast;
        if let Some(d) = dlg.get()
            && !d.open()
        {
            quien_abrio.set_value(
                document()
                    .active_element()
                    .and_then(|e| e.dyn_into::<leptos::web_sys::HtmlElement>().ok()),
            );
            let _ = d.show_modal();
        }
    });
    let cerrar = move || {
        if let Some(d) = dlg.get_untracked() {
            d.close();
        }
    };
    // Tocar fuera: el clic cae en el propio diálogo, no en su contenido.
    let fuera = move |ev: ev::MouseEvent| {
        use leptos::wasm_bindgen::JsCast;
        let en_el_velo = ev
            .target()
            .and_then(|t| t.dyn_into::<leptos::web_sys::Element>().ok())
            .is_some_and(|e| e.tag_name() == "DIALOG");
        if en_el_velo {
            cerrar();
        }
    };
    view! {
        <dialog
            class="dialogo hoja"
            node_ref=dlg
            aria-labelledby="hoja-titulo"
            on:click=fuera
            on:close=move |_| {
                if let Some(Some(e)) = quien_abrio.try_get_value() {
                    let _ = e.focus();
                }
                al_cerrar.run(());
            }
        >
            <div class="hoja-cuerpo">
                <header class="hoja-cabecera">
                    <h2 id="hoja-titulo">{titulo}</h2>
                    <button type="button" class="hoja-cerrar" aria-label=t!("casa-cerrar") on:click=move |_| cerrar()>
                        <svg viewBox="0 0 24 24" aria-hidden="true" focusable="false">
                            <path d="M6 6l12 12M18 6L6 18" />
                        </svg>
                    </button>
                </header>
                {children()}
            </div>
        </dialog>
    }
}

/// Un valor que se copia al tocarlo. Sin portapapeles (hace falta HTTPS),
/// el texto queda seleccionable igual.
#[component]
pub(super) fn Copiable(#[prop(into)] texto: String) -> impl IntoView {
    let copiado = RwSignal::new(false);
    let valor = texto.clone();
    view! {
        <button
            type="button"
            class="copiable mono"
            title=t!("casa-copiar")
            on:click=move |_| copiar(&valor, copiado)
        >
            {texto}
            <span class="copiable-si" role="status">
                {move || copiado.get().then(|| t!("casa-copiado"))}
            </span>
        </button>
    }
}

/// Copia `texto` y pone `copiado` durante un par de segundos.
pub(super) fn copiar(texto: &str, copiado: RwSignal<bool>) {
    let promesa = window().navigator().clipboard().write_text(texto);
    leptos::task::spawn_local(async move {
        if wasm_bindgen_futures::JsFuture::from(promesa).await.is_ok() {
            copiado.try_set(true);
            set_timeout(
                move || {
                    copiado.try_set(false);
                },
                std::time::Duration::from_secs(2),
            );
        }
    });
}
