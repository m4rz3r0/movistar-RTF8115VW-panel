//! Los dibujos de los dispositivos: tres tonos (`c1` claro, `c2` medio, `c3`
//! oscuro) que pone la hoja de estilos, y `cl` para la luz encendida.

use crate::dispositivos::Tipo;
use leptos::prelude::*;

/// Interior del SVG de 48 × 48 de cada tipo.
fn trazos(t: Tipo) -> &'static str {
    match t {
        Tipo::Movil => {
            r#"<rect class="c1" x="14" y="4" width="20" height="40" rx="5"/><rect class="c3" x="16.5" y="8" width="15" height="29" rx="1.5"/><path class="c2" d="M16.5 28c5 0 6-7 15-8v15.500a1.5 1.5 0 0 1-1.5 1.500H18a1.5 1.5 0 0 1-1.5-1.500z"/><circle class="c2" cx="24" cy="40.5" r="1.6"/>"#
        }
        Tipo::Tableta => {
            r#"<rect class="c1" x="8" y="5" width="32" height="38" rx="5"/><rect class="c3" x="11" y="9" width="26" height="28" rx="1.5"/><path class="c2" d="M11 29c8 0 10-9 26-10v16.500a1.5 1.5 0 0 1-1.5 1.500h-23a1.5 1.5 0 0 1-1.5-1.500z"/><circle class="c2" cx="24" cy="40" r="1.5"/>"#
        }
        Tipo::Portatil => {
            r#"<rect class="c1" x="8" y="9" width="32" height="23" rx="3"/><rect class="c3" x="10.5" y="11.5" width="27" height="18" rx="1"/><path class="c2" d="M10.5 25c8 0 10-7 27-8v11.500a1 1 0 0 1-1 1h-25a1 1 0 0 1-1-1z"/><path class="c1" d="M3 34h42l-2.2 4.200A3 3 0 0 1 40 40H8a3 3 0 0 1-2.8-1.800z"/><path class="c2" d="M19 34h10l-1 2h-8z"/>"#
        }
        Tipo::Ordenador => {
            r#"<rect class="c1" x="3" y="8" width="29" height="21" rx="3"/><rect class="c3" x="5.5" y="10.5" width="24" height="16" rx="1"/><path class="c2" d="M5.5 23c7 0 9-6 24-7v9.500a1 1 0 0 1-1 1h-22a1 1 0 0 1-1-1zM14 29h7l1 7h-9z"/><path class="c1" d="M10 36h15v3H10z"/><rect class="c1" x="34" y="7" width="11" height="32" rx="2.5"/><rect class="c3" x="36.5" y="11" width="6" height="2" rx="1"/><rect class="c3" x="36.5" y="15" width="6" height="2" rx="1"/><circle class="cl" cx="39.5" cy="33" r="1.7"/>"#
        }
        Tipo::Tele => {
            r#"<rect class="c1" x="2" y="8" width="44" height="27" rx="3"/><rect class="c3" x="4.5" y="10.5" width="39" height="22" rx="1"/><path class="c2" d="M4.5 28c12 0 15-10 39-11v14.500a1 1 0 0 1-1 1h-37a1 1 0 0 1-1-1z"/><path class="c1" d="M13 35l-4 6h3.500l3.5-6zM35 35l4 6h-3.500L32 35z"/><circle class="cl" cx="41" cy="33.8" r="1"/>"#
        }
        Tipo::Consola => {
            r#"<path class="c1" d="M14 13h20c8 0 11 9 12 17 .7 5-2 7-5 7-4 0-5-7-10-7H17c-5 0-6 7-10 7-3 0-5.7-2-5-7 1-8 4-17 12-17z"/><path class="c3" d="M13 17.500h3v3h3v3h-3v3h-3v-3h-3v-3h3z"/><circle class="c2" cx="34" cy="18.5" r="2"/><circle class="c2" cx="38" cy="22" r="2"/><circle class="c2" cx="30" cy="22" r="2"/><circle class="cl" cx="34" cy="25.5" r="2"/><circle class="c2" cx="24" cy="18" r="1.5"/>"#
        }
        Tipo::Camara => {
            r#"<path class="c2" d="M21 34h6v5h-6z"/><path class="c1" d="M13 39h22a3 3 0 0 1 3 3v1H10v-1a3 3 0 0 1 3-3z"/><rect class="c1" x="9" y="5" width="30" height="30" rx="15"/><circle class="c3" cx="24" cy="20" r="10"/><circle class="c2" cx="24" cy="20" r="5.5"/><circle class="c1" cx="26" cy="18" r="1.7"/><circle class="cl" cx="24" cy="32" r="1.2"/>"#
        }
        Tipo::Altavoz => {
            r#"<path class="c1" d="M12 10c0-3 5-5 12-5s12 2 12 5v28c0 3-5 5-12 5s-12-2-12-5z"/><ellipse class="c2" cx="24" cy="10" rx="12" ry="5"/><ellipse class="cl" cx="24" cy="10" rx="5" ry="1.9"/><path class="c3" d="M16 20h2v14h-2zM20 21h2v15h-2zM24 21h2v15h-2zM28 21h2v15h-2zM32 20h0v14h0z"/>"#
        }
        Tipo::Domotica => {
            r#"<path class="c1" d="M24 4a14 14 0 0 0-8.5 25.100c1.8 1.4 2.5 2.9 2.5 4.900h12c0-2 .7-3.5 2.5-4.900A14 14 0 0 0 24 4z"/><path class="cl" d="M24 9.500a8.5 8.5 0 0 0-8.5 8.500h3a5.5 5.5 0 0 1 5.5-5.500z"/><path class="c2" d="M18 36h12v3H18zM19 40.500h10l-1.5 3h-7z"/><path class="c3" d="M22.5 34V22h3v12z"/>"#
        }
        Tipo::Impresora => {
            r#"<path class="c2" d="M13 5h22v13H13z"/><rect class="c1" x="4" y="16" width="40" height="19" rx="4"/><path class="c3" d="M11 27h26v3H11z"/><path class="c1" d="M13 29h22v14H13z"/><path class="c2" d="M17 33h14v1.800H17zM17 37h9v1.800h-9z"/><circle class="cl" cx="38" cy="21.5" r="1.7"/>"#
        }
        Tipo::Servidor => {
            r#"<rect class="c1" x="7" y="5" width="34" height="11.5" rx="3"/><rect class="c1" x="7" y="18.3" width="34" height="11.5" rx="3"/><rect class="c1" x="7" y="31.5" width="34" height="11.5" rx="3"/><path class="c3" d="M12 9.500h14v2.500H12zM12 22.800h14v2.500H12zM12 36h14v2.500H12z"/><circle class="cl" cx="35" cy="10.7" r="1.8"/><circle class="cl" cx="35" cy="24" r="1.8"/><circle class="c2" cx="35" cy="37.2" r="1.8"/>"#
        }
        Tipo::Otro => {
            r#"<rect class="c1" x="9" y="9" width="30" height="30" rx="8"/><path class="c3" d="M24 15a6.5 6.5 0 0 0-6.5 6.500h3.200a3.3 3.3 0 1 1 5 2.800c-1.9 1.2-3.3 2.5-3.3 5h3.200c0-1.3.7-1.9 2-2.700A6.5 6.5 0 0 0 24 15z"/><circle class="c3" cx="24" cy="32.5" r="1.9"/>"#
        }
    }
}

/// El dibujo de un dispositivo (decorativo: su nombre va al lado).
#[component]
pub(super) fn Dibujo(tipo: Tipo, #[prop(optional)] apagado: bool) -> impl IntoView {
    view! {
        <svg
            class="dibujo"
            class:apagado=apagado
            viewBox="0 0 48 48"
            aria-hidden="true"
            focusable="false"
            inner_html=trazos(tipo)
        ></svg>
    }
}
