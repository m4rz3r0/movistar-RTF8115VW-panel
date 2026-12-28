//! La lista blanca de escrituras: el campo `comprobada` de cada escritura o
//! acción.
//!
//! El panel solo escribe con lo comprobado en el router real
//! ([`Funcion::comprobada`]): lo demás solo se lee. Marcar una función como
//! comprobada es cambiar su línea en `funciones.toml`
//! (`comprobada = false` → `comprobada = "ida y vuelta"`). Falla cerrada:
//! sin el campo, no está comprobada (y una prueba exige que toda escritura
//! lo lleve, para que se decida a propósito).
//!
//! Las pruebas contra router-sim lo habilitan todo con
//! [`Catalogo::habilitar_todo_para_pruebas`], que solo vale en un binario
//! de depuración.

use crate::{Catalogo, Comprobacion, Funcion, Tipo};

/// Referencia que pone [`Catalogo::habilitar_todo_para_pruebas`].
pub const EN_PRUEBAS: &str = "habilitada para las pruebas contra router-sim";

/// Reglas del campo al cargar: solo en escrituras y acciones, con una
/// referencia no vacía o `false`.
pub(crate) fn validar(f: &Funcion) -> Result<(), &'static str> {
    for (modelo, c) in &f.comprobada_en {
        if f.tipo == Tipo::Lectura {
            return Err("una lectura no lleva comprobada_en");
        }
        if modelo.trim().is_empty() || modelo == crate::MODELO_BASE {
            return Err("comprobada_en con un modelo vacío o el base (ese va en `comprobada`)");
        }
        match c {
            Comprobacion::Valor(true) => {
                return Err("comprobada_en = true sin referencia: pon la de la prueba");
            }
            Comprobacion::Referencia(r) if r.trim().is_empty() => {
                return Err("comprobada_en sin referencia");
            }
            _ => {}
        }
    }
    match (&f.comprobada, f.tipo) {
        (Some(_), Tipo::Lectura) => Err("una lectura no lleva comprobada"),
        (Some(Comprobacion::Valor(true)), _) => {
            Err("comprobada = true sin referencia: pon la de la prueba en el router real")
        }
        (Some(Comprobacion::Referencia(r)), _) if r.trim().is_empty() => {
            Err("comprobada sin referencia")
        }
        _ => Ok(()),
    }
}

impl Catalogo {
    /// Las escrituras y acciones comprobadas en el router real, en el orden
    /// del fichero.
    pub fn comprobadas(&self) -> impl Iterator<Item = &Funcion> {
        self.todas().iter().filter(|f| f.comprobada())
    }

    /// El modelo del router al que escribe el panel;
    /// [`MODELO_BASE`](crate::MODELO_BASE) hasta que se lea otro
    /// ([`Catalogo::fijar_modelo`]).
    pub fn modelo(&self) -> String {
        self.modelo
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Fija el modelo del router (lo lee el panel en su resumen). Lo
    /// comparten todas las copias de este catálogo.
    pub fn fijar_modelo(&self, modelo: &str) {
        *self.modelo.write().unwrap_or_else(|e| e.into_inner()) = modelo.to_owned();
        self.modelo_leido
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// El modelo que se ha leído del router ([`Catalogo::fijar_modelo`]);
    /// `None` mientras no se haya leído ninguno (entonces
    /// [`Catalogo::modelo`] es [`MODELO_BASE`](crate::MODELO_BASE), pero no
    /// se sabe cuál es).
    pub fn modelo_leido(&self) -> Option<String> {
        self.modelo_leido
            .load(std::sync::atomic::Ordering::Relaxed)
            .then(|| self.modelo())
    }

    /// ¿Puede el panel escribir con `f` en el router de ahora? Lo
    /// comprobado en su modelo ([`Funcion::comprobada_para`]) o, en las
    /// pruebas contra router-sim, todo lo que no es una lectura
    /// ([`Catalogo::habilitar_todo_para_pruebas`]), en cualquier modelo,
    /// salvo lo quitado con [`Catalogo::quitar_comprobada`].
    pub fn escribible(&self, f: &Funcion) -> bool {
        if self.todo_habilitado {
            return f.tipo != Tipo::Lectura && f.comprobada();
        }
        f.comprobada_para(&self.modelo())
    }

    /// Da por comprobadas todas las escrituras y acciones. Solo para las
    /// pruebas contra router-sim, que recorren los caminos felices de lo que
    /// aún no se ha comprobado; el servidor solo lo hace con
    /// `RP_E2E_HABILITAR_TODO` en un binario de depuración. Sin
    /// `debug_assertions` (release) no hace nada. Devuelve si lo hizo.
    #[doc(hidden)]
    pub fn habilitar_todo_para_pruebas(&mut self) -> bool {
        habilitar(self, cfg!(debug_assertions))
    }

    /// Da por no comprobada la función `nombre`. Solo restringe, así que no
    /// necesita un binario de depuración: las pruebas de la 1.0 la usan para
    /// tener una función sin comprobar fija aunque se comprueben más en el
    /// router real. Devuelve si la encontró.
    #[doc(hidden)]
    pub fn quitar_comprobada(&mut self, nombre: &str) -> bool {
        match self.funciones.iter_mut().find(|f| f.name == nombre) {
            Some(f) => {
                f.comprobada = Some(Comprobacion::Valor(false));
                f.comprobada_en.clear();
                true
            }
            None => false,
        }
    }
}

/// [`Catalogo::habilitar_todo_para_pruebas`] con `depuracion` explícito.
fn habilitar(c: &mut Catalogo, depuracion: bool) -> bool {
    if !depuracion {
        return false;
    }
    for f in c.funciones.iter_mut().filter(|f| f.tipo != Tipo::Lectura) {
        f.comprobada = Some(Comprobacion::Referencia(EN_PRUEBAS.into()));
    }
    c.todo_habilitado = true;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat() -> Catalogo {
        Catalogo::load().expect("funciones.toml válido")
    }

    /// Las comprobadas en el router real en la 1.0. Al comprobar una más,
    /// se cambia su línea en `funciones.toml` y se añade aquí.
    #[test]
    fn comprobadas_de_la_1_0() {
        let c = cat();
        let nombres: Vec<&str> = c.comprobadas().map(|f| f.name.as_str()).collect();
        let mut esperadas = vec![
            "cbSetTr69Config",
            "cbSetTimeNtp",
            "cbSetSyslog",
            "cbSetWifiAccPt",
            "cbSetVoiceSip",
            "cbAddUser",
            "cbDeleteUser",
            "scbidirectionalflt.cmd?action=add",
            "scbidirectionalflt.cmd?action=remove",
            "cbSetUpnpCfg",
            "cbSetMcastIgmpSetting",
            "cbSetDiagConfig",
            "cbSetMcastIntf",
            "cbSetVoicePhysical",
            "cbSetRipIntf",
            "cbSetDnsRelay",
            "cbDhcpV4SvrPoolSetStatic",
            "cbSetLanIPv6Config",
            "cbSetWifi",
            "cbSetNatPortMapping",
            "cbReboot",
            "cbSetNatConfig",
            "cbSetNatConfig.loopback",
            "scbidirectionalflt.cmd?action=add.regla",
            "scbidirectionalflt.cmd?action=modify",
            "scbidirectionalflt.cmd?action=add.filtro",
            "scbidirectionalflt.cmd?action=modify.filtro",
            "scbidirectionalflt.cmd?action=remove.filtro",
            "cbSetClassification",
            "cbSetLocalTime",
            "cbSaveConfig",
            "cbDownloadConfig",
            "cbSetDhcpv4ServerPool",
        ];
        let mut vistas = nombres.clone();
        esperadas.sort_unstable();
        vistas.sort_unstable();
        assert_eq!(vistas, esperadas);
    }

    /// Las comprobadas en el RTF8316VW (`comprobada_en`). Al comprobar una
    /// más en ese router, se añade su línea en `funciones.toml` y aquí.
    #[test]
    fn comprobadas_en_el_rtf8316vw() {
        let c = cat();
        let mut vistas: Vec<&str> = c
            .todas()
            .iter()
            .filter(|f| f.comprobada_para("RTF8316VW"))
            .map(|f| f.name.as_str())
            .collect();
        vistas.sort_unstable();
        assert_eq!(
            vistas,
            [
                "cbSetDiagConfig",
                "cbSetDnsRelay",
                "cbSetNatConfig",
                "cbSetNatPortMapping",
                "cbSetSyslog",
                "cbSetTimeNtp",
                "cbSetUpnpCfg"
            ]
        );
    }

    /// Lo comprobado depende del modelo: en el base, `comprobada`; en otro,
    /// solo su `comprobada_en`. El modelo lo comparten las copias.
    #[test]
    fn escribible_segun_el_modelo() {
        let toml = r#"
[[funcion]]
name = "cbSetA"
area = "sistema"
origen = "avanzada"
tipo = "escritura"
pagina = "a.asp"
descripcion = "A"
riesgo = "bajo"
acceso = "no_corta"
comprobada = "ida y vuelta"

[[funcion]]
name = "cbSetB"
area = "sistema"
origen = "avanzada"
tipo = "escritura"
pagina = "b.asp"
descripcion = "B"
riesgo = "bajo"
acceso = "no_corta"
comprobada = "ida y vuelta"
comprobada_en = { RTF8316VW = "ida y vuelta en el RTF8316VW" }
"#;
        let c = Catalogo::from_toml(toml).unwrap();
        let copia = c.clone();
        let (a, b) = (c.funcion("cbSetA").unwrap(), c.funcion("cbSetB").unwrap());
        assert_eq!(c.modelo(), crate::MODELO_BASE);
        assert_eq!(c.modelo_leido(), None, "aún no se ha leído ninguno");
        assert!(c.escribible(a) && c.escribible(b));
        copia.fijar_modelo("RTF8316VW");
        assert_eq!(c.modelo_leido().as_deref(), Some("RTF8316VW"));
        assert!(!c.escribible(a), "sin comprobada_en, no");
        assert!(c.escribible(b));
        c.fijar_modelo("OTRO");
        assert!(
            !c.escribible(a) && !c.escribible(b),
            "modelo desconocido: nada"
        );
        // En las pruebas contra router-sim, todo en cualquier modelo.
        let mut todo = c.clone();
        assert!(todo.habilitar_todo_para_pruebas());
        assert!(todo.escribible(todo.funcion("cbSetA").unwrap()));
        assert!(todo.quitar_comprobada("cbSetA"));
        assert!(!todo.escribible(todo.funcion("cbSetA").unwrap()));
    }

    #[test]
    fn comprobada_en_mal_puesta_no_carga() {
        let base = |extra: &str| {
            format!(
                "[[funcion]]\nname = \"cbSetA\"\narea = \"sistema\"\norigen = \"avanzada\"\n\
                 tipo = \"escritura\"\npagina = \"a.asp\"\ndescripcion = \"A\"\n\
                 riesgo = \"bajo\"\nacceso = \"no_corta\"\ncomprobada = false\n{extra}\n"
            )
        };
        assert!(Catalogo::from_toml(&base("")).is_ok());
        for mal in [
            "comprobada_en = { RTF8316VW = true }",
            "comprobada_en = { RTF8316VW = \" \" }",
            "comprobada_en = { RTF8115VW = \"ida y vuelta\" }",
        ] {
            assert!(Catalogo::from_toml(&base(mal)).is_err(), "{mal}");
        }
    }

    /// Toda escritura o acción dice si está comprobada (una referencia o
    /// `false`): que nadie la deje sin decidir.
    #[test]
    fn toda_escritura_lo_decide() {
        let c = cat();
        let sin: Vec<&str> = c
            .todas()
            .iter()
            .filter(|f| f.tipo != Tipo::Lectura && f.comprobada.is_none())
            .map(|f| f.name.as_str())
            .collect();
        assert!(sin.is_empty(), "escrituras sin `comprobada`: {sin:?}");
    }

    /// Sin el campo o con `false`, no está comprobada; una lectura con él,
    /// `true` o una referencia vacía no cargan.
    #[test]
    fn falla_cerrada() {
        let escritura = |extra: &str| {
            format!(
                "[[funcion]]\nname = \"cbGetX\"\narea = \"wan\"\norigen = \"avanzada\"\n\
                 tipo = \"lectura\"\ndescripcion = \"x\"\nriesgo = \"bajo\"\n\
                 [[funcion]]\nname = \"cbSetX\"\narea = \"wan\"\norigen = \"avanzada\"\n\
                 tipo = \"accion\"\ndescripcion = \"x\"\nriesgo = \"alto\"\n\
                 acceso = \"puede_cortar\"\npagina = \"x.asp\"\n{extra}\n"
            )
        };
        let comprobada = |extra: &str| {
            Catalogo::from_toml(&escritura(extra))
                .map(|c| c.funcion("cbSetX").unwrap().comprobada())
        };
        assert_eq!(comprobada(""), Ok(false));
        assert_eq!(comprobada("comprobada = false"), Ok(false));
        assert_eq!(comprobada("comprobada = \"ida y vuelta\""), Ok(true));
        assert!(comprobada("comprobada = true").is_err());
        assert!(comprobada("comprobada = \" \"").is_err());
        let lectura = escritura("").replace(
            "riesgo = \"bajo\"\n",
            "riesgo = \"bajo\"\ncomprobada = \"x\"\n",
        );
        assert!(Catalogo::from_toml(&lectura).is_err());
    }

    /// Habilitar para las pruebas las da todas por comprobadas, salvo en un
    /// binario sin `debug_assertions`.
    #[test]
    fn habilitar_solo_en_depuracion() {
        let mut c = cat();
        assert!(!habilitar(&mut c, false));
        assert_eq!(c.comprobadas().count(), cat().comprobadas().count());
        assert!(habilitar(&mut c, true));
        assert!(
            c.todas()
                .iter()
                .all(|f| f.tipo == Tipo::Lectura || f.comprobada())
        );
        assert!(c.funcion("cbGetSummary").unwrap().comprobada.is_none());
    }
}
