//! Las lecturas del router de una sola petición de Ajustes, hechas una vez.
//!
//! Una acción sobre varias reglas de puertos o reservas comprueba cada una
//! con la lista, la red de casa y los dispositivos: leyéndolos cada vez,
//! borrar diez reservas serían unas treinta llamadas al router (con su pausa
//! mínima entre ellas, segundos). Aquí cada lectura se hace la primera vez
//! que se pide y las siguientes de la misma petición usan esa: son datos de
//! hace milisegundos y la petición no escribe nada. No es la caché de las
//! páginas ([`crate::lecturas`]): no dura más que la petición, y un error
//! no se guarda (se vuelve a intentar si se pide otra vez).

use crate::state::AppState;
use hgu::{
    models::{LanHost, StaticLease},
    read::{POOL, lan_ipv4_de},
    xml::XmlNode,
};
use std::net::Ipv4Addr;

const HOSTS: &str = "cbGetLanHostList";
const RESERVAS: &str = "cbDhcpV4SvrPoolGetStatic";
const LAN: &str = "cbGetLanIPv4Addr";

/// Una respuesta del router: función, parámetros y lo que respondió.
type Leida = (String, Vec<(String, String)>, XmlNode);

/// Las respuestas del router de la petición, por función y parámetros.
#[derive(Default)]
pub(super) struct LecturasPeticion {
    leidas: Vec<Leida>,
}

impl LecturasPeticion {
    /// La respuesta de `funcion` con `params`: la ya leída en esta
    /// petición o, si no, la del router.
    pub(super) async fn llamar(
        &mut self,
        state: &AppState,
        funcion: &str,
        params: &[(&str, &str)],
    ) -> Result<&XmlNode, hgu::Error> {
        let es = |f: &str, p: &[(String, String)]| {
            f == funcion
                && p.len() == params.len()
                && p.iter()
                    .zip(params)
                    .all(|((a, b), (c, d))| a == c && b == d)
        };
        let i = match self.leidas.iter().position(|(f, p, _)| es(f, p)) {
            Some(i) => i,
            None => {
                let n = state.hgu.call(funcion, params).await?;
                let params = params
                    .iter()
                    .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                    .collect();
                self.leidas.push((funcion.to_owned(), params, n));
                self.leidas.len() - 1
            }
        };
        Ok(&self.leidas[i].2)
    }

    /// Como [`hgu::read::lan_ipv4`].
    pub(super) async fn lan_ipv4(
        &mut self,
        state: &AppState,
    ) -> Result<Option<(Ipv4Addr, Ipv4Addr)>, hgu::Error> {
        Ok(lan_ipv4_de(self.llamar(state, LAN, &[]).await?))
    }

    /// Como [`hgu::read::lan_hosts`].
    pub(super) async fn hosts(&mut self, state: &AppState) -> Result<Vec<LanHost>, hgu::Error> {
        Ok(LanHost::parse_all(self.llamar(state, HOSTS, &[]).await?))
    }

    /// Como [`hgu::read::static_leases`].
    pub(super) async fn reservas(
        &mut self,
        state: &AppState,
    ) -> Result<Vec<StaticLease>, hgu::Error> {
        Ok(StaticLease::parse_all(
            self.llamar(state, RESERVAS, &POOL).await?,
        ))
    }
}
