//! Textos de la interfaz sacados de su clave: las pruebas comparan con lo
//! que dice el `.ftl`, no con una copia de la frase que se queda vieja al
//! retocar la redacción.

use i18n::{FluentArgs, FluentValue, Idioma};

/// El texto de `clave` en castellano, sin argumentos.
pub fn es(clave: &str) -> String {
    tr(Idioma::Es, clave, &[])
}

/// El texto de `clave` en castellano, con `args`.
pub fn es_con(clave: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    tr(Idioma::Es, clave, args)
}

/// El texto de `clave` en castellano hasta donde va el argumento `arg`: lo
/// fijo de un mensaje cuyo dato no importa a la prueba.
pub fn es_hasta(clave: &str, arg: &str) -> String {
    let marca = "\u{0}";
    let texto = es_con(clave, &[(arg, marca.into())]);
    let (antes, _) = texto
        .split_once(marca)
        .unwrap_or_else(|| panic!("«{clave}» no usa «{arg}»"));
    antes.to_owned()
}

/// El texto de `clave` en `idioma`. Una clave que no existe hace fallar la
/// prueba: `tr` devolvería la propia clave y la comparación no diría nada.
pub fn tr(idioma: Idioma, clave: &str, args: &[(&str, FluentValue<'_>)]) -> String {
    assert!(i18n::existe(idioma, clave), "no existe la clave «{clave}»");
    let mut a = FluentArgs::new();
    for (k, v) in args {
        a.set(*k, v.clone());
    }
    i18n::tr(idioma, clave, (!args.is_empty()).then_some(&a))
}
