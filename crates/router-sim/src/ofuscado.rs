//! La ofuscación de usuario y contraseña del router. Es una copia propia
//! del simulador escrita desde su JavaScript, no la del panel, para que las
//! pruebas no se den la razón a sí mismas.
//!
//! La web oficial pasa `loginUsername`, `loginPassword`, `rqUsername`,
//! `rqPasswd`, y en `js/user_profile.js` (líneas 181–183) `rqUser`,
//! `rqOPwd` y `rqNPwd`, por `mess_userpass`, que hace un XOR 0x1f a cada
//! unidad de `charCodeAt` y vuelve a montar la cadena con
//! `String.fromCharCode`. Como en JavaScript, va por unidades UTF-16 (un
//! carácter fuera del plano básico son dos). Es involutiva: con ella se lee
//! lo que llega.

/// `mess_userpass` del router sobre `s`: XOR 0x1f a cada unidad UTF-16.
pub(crate) fn deshacer(s: &str) -> String {
    let unidades: Vec<u16> = s.encode_utf16().map(|u| u ^ 0x1f).collect();
    String::from_utf16_lossy(&unidades)
}
