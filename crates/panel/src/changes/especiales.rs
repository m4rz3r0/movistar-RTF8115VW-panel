//! Escrituras del gestor que no siguen el molde del catálogo: el
//! cortafuegos (la regla «sin ping» y el editor completo de reglas y
//! filtros), que tiene su propio módulo ([`cortafuegos`]).

use super::*;
use crate::validacion_real::Funcion3;

mod cortafuegos;
pub(super) mod hora_local;
pub(super) mod opcion_dhcp;
pub(super) use cortafuegos::BELONG as BELONG_CORTAFUEGOS;
pub(crate) use cortafuegos::{SIN_PING_YA_PUESTA, filas_del_cortafuegos};

/// Una escritura especial del gestor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Especial {
    /// Las reglas del cortafuegos: la «sin ping» (alta y su baja) y las del
    /// editor completo (alta, edición y baja), con el RID como id.
    Cortafuegos,
    /// Los filtros del cortafuegos del editor completo (alta, edición y
    /// baja de uno vacío), con el FID como id.
    FiltroCortafuegos,
}

impl Especial {
    /// La especial de `f`, si lo es.
    pub(super) fn de(f: &Funcion) -> Option<Especial> {
        match f.name.as_str() {
            hgu::cortafuegos::ALTA
            | hgu::cortafuegos::BAJA
            | hgu::cortafuegos::ALTA_REGLA
            | hgu::cortafuegos::MODIFICAR => Some(Especial::Cortafuegos),
            n if hgu::cortafuegos::es_de_filtro(n) => Some(Especial::FiltroCortafuegos),
            _ => None,
        }
    }

    /// Lectura con la que se planifica y se comprueba.
    pub(super) fn lectura(self) -> Lectura {
        match self {
            Especial::Cortafuegos | Especial::FiltroCortafuegos => Lectura::Cortafuegos,
        }
    }

    /// Función y parámetros que borran la instancia `id` (con los valores
    /// del plan, `valores`: el filtro de una regla del cortafuegos; un
    /// filtro, por su FID).
    pub(super) fn baja(
        self,
        id: &str,
        valores: &BTreeMap<String, String>,
    ) -> (&'static str, Vec<(String, String)>) {
        match self {
            Especial::Cortafuegos => cortafuegos::baja(id, valores),
            Especial::FiltroCortafuegos => cortafuegos::baja_de_filtro(id),
        }
    }
}

impl ChangeManager {
    /// Plan de una escritura especial ([`Especial`]; ver el módulo), con sus
    /// guardas, que valen también con `explicito` (deshacer, reversión).
    pub(super) async fn planificar_especial(
        &self,
        e: Especial,
        f: &Funcion,
        req: &ChangeRequest,
        explicito: bool,
    ) -> Result<Plan, CambioError> {
        // El interruptor de la validación real vale aquí, venga de donde
        // venga la petición (tarjeta, Biblioteca o fabricada). El deshacer y
        // la reversión (`explicito`) siguen: vuelven a lo que ya había. El
        // editor completo del cortafuegos no tiene interruptor: lo frena la
        // lista blanca del catálogo.
        let interruptor = match e {
            Especial::Cortafuegos if req.funcion == hgu::cortafuegos::ALTA && !req.borrar => {
                Some(Funcion3::SinPing)
            }
            Especial::Cortafuegos | Especial::FiltroCortafuegos => None,
        };
        if let Some(m) = interruptor
            .filter(|_| !explicito)
            .and_then(|f3| self.sin_validar(f3))
        {
            return Err(CambioError::Bloqueada(Motivo::new(m)));
        }
        self.planificar_cortafuegos(f, req).await
    }
}

/// La función del catálogo con la que se anota `plan`: la baja de una
/// instancia especial es otra escritura (la baja de la
/// regla «sin ping» del cortafuegos; ver [`Especial::baja`]). Lo demás se
/// anota con su nombre del catálogo, no con su CGI: varias funciones
/// comparten la misma escritura (`cbSetNatConfig.loopback`, `add.regla`,
/// `modify.filtro`…) y el deshacer necesita saber cuál fue; lo enviado
/// queda en la solicitud del paso.
pub(super) fn funcion_enviada(plan: &Plan) -> &str {
    match Especial::de(&plan.funcion) {
        Some(Especial::Cortafuegos | Especial::FiltroCortafuegos)
            if plan.funcion.name != hgu::cortafuegos::ALTA =>
        {
            plan.funcion.name.as_str()
        }
        Some(e) if plan.operacion == Operacion::Borrar => {
            e.baja(plan.instancia.as_deref().unwrap_or_default(), &plan.valores)
                .0
        }
        _ => plan.funcion.name.as_str(),
    }
}
