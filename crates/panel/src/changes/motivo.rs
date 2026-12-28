//! [`Motivo`]: por qué falló algo del gestor, como clave de traducción con
//! sus argumentos y, aparte, lo técnico. La interfaz lo pinta en el idioma
//! de quien lo mira ([`Motivo::texto`]); el registro, en castellano
//! ([`Display`](std::fmt::Display)). Lo técnico (el texto del router, los
//! nombres de la API) no se traduce y nunca va en el texto.
//!
//! Las claves de los motivos que acaban en el historial ([`Motivo::nota`])
//! quedan guardadas en las bases de datos: **no se renombran ni se borran**.

use super::nota::Nota;
use i18n::{FluentArgs, Idioma, tr};

/// Un motivo: clave del `.ftl`, sus argumentos (`$nombre`) y lo técnico;
/// o una [`Nota`] ya compuesta de varios trozos ([`Motivo::de_nota`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Motivo {
    clave: &'static str,
    args: Vec<(&'static str, String)>,
    tecnico: Option<String>,
    nota: Option<Box<Nota>>,
}

impl Motivo {
    /// Un motivo sin argumentos.
    pub fn new(clave: &'static str) -> Motivo {
        Motivo {
            clave,
            args: Vec::new(),
            tecnico: None,
            nota: None,
        }
    }

    /// Un motivo compuesto: una nota del gestor con varios trozos (el paso
    /// que falló, lo que se revirtió…).
    pub fn de_nota(nota: Nota) -> Motivo {
        Motivo {
            clave: NOTA,
            args: Vec::new(),
            tecnico: None,
            nota: Some(Box::new(nota)),
        }
    }

    /// Lo técnico de un error del cliente del router, sin su texto en
    /// castellano: lo que dijo el router o la red, o el tipo de error.
    pub fn tecnico_de(e: &hgu::Error) -> String {
        Motivo::de_router(e)
            .tecnico
            .unwrap_or_else(|| format!("{e:?}"))
    }

    /// Con el argumento `$nombre` = `valor`.
    pub fn con(mut self, nombre: &'static str, valor: impl ToString) -> Motivo {
        self.args.push((nombre, valor.to_string()));
        self
    }

    /// Con lo técnico (el texto del router, el nombre de la función…).
    pub fn tecnico(mut self, detalle: impl Into<String>) -> Motivo {
        self.tecnico = Some(detalle.into());
        self
    }

    /// El motivo de un error del cliente del router: su clave según el
    /// tipo (sin el texto en castellano de `hgu`) y, en lo técnico, lo que
    /// dijo el router o la red.
    pub fn de_router(e: &hgu::Error) -> Motivo {
        use hgu::{Error as E, Rechazo};
        match e {
            E::Network(d) => Motivo::new(ROUTER_RED).tecnico(d.clone()),
            E::Auth(Rechazo::Credenciales) => Motivo::new(ROUTER_CREDENCIALES),
            E::Auth(Rechazo::Bloqueado) => Motivo::new(ROUTER_BLOQUEADO),
            E::Auth(Rechazo::OtraSesion) => Motivo::new(ROUTER_OTRA_SESION),
            E::SessionExpired(d) => Motivo::new(ROUTER_SESION).tecnico(d.clone()),
            E::CallFailed {
                name,
                result,
                error,
            } => Motivo::new(ROUTER_RECHAZA).tecnico(if error.is_empty() {
                format!("{name}: Result={result}")
            } else {
                format!("{name}: Result={result}, {error}")
            }),
            E::NoConfigurado => Motivo::new(ROUTER_SIN_CONFIGURAR),
            E::Unexpected(d) => Motivo::new(ROUTER_INESPERADA).tecnico(d.clone()),
            E::SinInstancia(d) => Motivo::new(ROUTER_SIN_INSTANCIA).tecnico(d.clone()),
        }
    }

    /// ¿Es el motivo de clave `clave`?
    pub fn tiene_clave(&self, clave: &str) -> bool {
        self.clave == clave
    }

    /// Lo técnico, si lo tiene.
    pub fn detalle(&self) -> Option<&str> {
        self.tecnico.as_deref()
    }

    fn fluent(&self) -> FluentArgs<'_> {
        let mut a = FluentArgs::new();
        for (k, v) in &self.args {
            a.set(*k, v.as_str());
        }
        a
    }

    /// El texto en `idioma`, sin lo técnico.
    pub fn en(&self, idioma: Idioma) -> String {
        match &self.nota {
            Some(n) => n.en(idioma),
            None => tr(idioma, self.clave, Some(&self.fluent())),
        }
    }

    /// El texto en el idioma de la petición (o de la página), sin lo
    /// técnico.
    pub fn texto(&self) -> String {
        self.en(crate::ui::i18n::idioma_actual())
    }

    /// El motivo como nota del historial (con lo técnico aparte).
    pub fn nota(&self) -> Nota {
        if let Some(n) = &self.nota {
            return (**n).clone();
        }
        let args: Vec<(&str, String)> = self.args.iter().map(|(k, v)| (*k, v.clone())).collect();
        let n = Nota::con(self.clave, &args);
        match &self.tecnico {
            Some(t) => n.tecnico(t.clone()),
            None => n,
        }
    }
}

/// Para el registro: en castellano, con lo técnico entre corchetes.
impl std::fmt::Display for Motivo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(n) = &self.nota {
            return f.write_str(&n.para_registro());
        }
        f.write_str(&self.en(Idioma::Es))?;
        if let Some(t) = &self.tecnico {
            write!(f, " [{t}]")?;
        }
        Ok(())
    }
}

/// Clave de un motivo compuesto ([`Motivo::de_nota`]): no se traduce
/// nunca (el texto sale de la nota).
const NOTA: &str = "motivo-nota";

// Motivos de los errores del cliente del router ([`Motivo::de_router`]).
pub const ROUTER_RED: &str = "motivo-router-red";
pub const ROUTER_CREDENCIALES: &str = "motivo-router-credenciales";
pub const ROUTER_BLOQUEADO: &str = "motivo-router-bloqueado";
pub const ROUTER_OTRA_SESION: &str = "motivo-router-otra-sesion";
pub const ROUTER_SESION: &str = "motivo-router-sesion";
pub const ROUTER_RECHAZA: &str = "motivo-router-rechaza";
pub const ROUTER_SIN_CONFIGURAR: &str = "motivo-router-sin-configurar";
pub const ROUTER_INESPERADA: &str = "motivo-router-inesperada";
pub const ROUTER_SIN_INSTANCIA: &str = "motivo-router-sin-instancia";

/// Un fallo del propio panel (la base de datos, el cifrado): el detalle va
/// en lo técnico y en el registro.
pub const INTERNO: &str = "motivo-interno";
/// Un campo que no vale (`$campo`, su parámetro).
pub const VALOR_CAMPO: &str = "motivo-valor-campo";

#[cfg(test)]
mod tests {
    use super::*;

    /// Con la interfaz en inglés, el bloqueo del router salía en castellano
    /// detrás del texto en inglés.
    #[test]
    fn el_error_del_router_sale_en_cada_idioma() {
        let m = Motivo::de_router(&hgu::Error::Auth(hgu::Rechazo::Bloqueado));
        let en = m.en(Idioma::En);
        assert!(en.starts_with("the router has locked sign-in"), "{en}");
        assert!(m.en(Idioma::Es).starts_with("el router tiene bloqueado"));
        // El registro, en castellano y con lo técnico aparte.
        let e = hgu::Error::CallFailed {
            name: "cbSetX".into(),
            result: "3".into(),
            error: "BAD_PARAM".into(),
        };
        let m = Motivo::de_router(&e);
        assert_eq!(m.en(Idioma::En), "the router rejected the request");
        assert_eq!(m.detalle(), Some("cbSetX: Result=3, BAD_PARAM"));
        assert_eq!(
            m.to_string(),
            "el router rechazó la petición [cbSetX: Result=3, BAD_PARAM]"
        );
    }

    #[test]
    fn la_longitud_se_dice_en_cada_idioma() {
        let c = catalogo::Catalogo::load().unwrap();
        let p = c
            .funcion("cbSetWifiAccPt")
            .and_then(|f| f.parametro("key_phrase"))
            .unwrap();
        let m = super::super::plan::validar(p, "corta", true).unwrap_err();
        assert_eq!(
            m.en(Idioma::Es),
            "key_phrase: debe tener de 8 a 63 caracteres ASCII o 64 cifras hexadecimales"
        );
        assert_eq!(
            m.en(Idioma::En),
            "key_phrase: must have from 8 to 63 ASCII characters or 64 hexadecimal digits"
        );
        assert!(
            !m.to_string().contains("corta"),
            "el error no lleva el secreto"
        );
    }

    #[test]
    fn un_motivo_compuesto_es_su_nota() {
        let n = Nota::clave(super::super::nota::SIN_CONFIRMAR)
            .tecnico("x")
            .y(Nota::clave(super::super::nota::SIGUE_COMO_ANTES));
        let m = Motivo::de_nota(n.clone());
        assert_eq!(m.nota(), n);
        assert_eq!(m.en(Idioma::Es), n.en(Idioma::Es));
        assert_eq!(m.to_string(), n.para_registro());
    }
}
