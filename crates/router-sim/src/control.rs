//! Control del simulador desde las pruebas (`SimControl`).

use crate::LAN_PORT;
use crate::estado::{HangAfterWrite, Inner};
use crate::lecturas::{read_node, valor_de};
use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

/// Control del simulador desde las pruebas. Barato de clonar.
#[derive(Clone)]
pub struct SimControl {
    pub(crate) inner: Arc<Inner>,
}

impl SimControl {
    /// Si `true`, el router deja de responder (las peticiones quedan colgadas).
    pub fn set_unresponsive(&self, on: bool) {
        self.inner.unresponsive.store(on, Ordering::SeqCst);
    }

    /// Retarda cada respuesta `retardo` (cero, sin retardo), como la latencia
    /// del router real. También se cambia por HTTP: `POST /__sim/retardo`
    /// con los milisegundos en el cuerpo.
    pub fn set_retardo(&self, retardo: Duration) {
        let ms = u64::try_from(retardo.as_millis()).unwrap_or(u64::MAX);
        self.inner.retardo_ms.store(ms, Ordering::SeqCst);
    }

    /// Caduca todas las sesiones (básicas y avanzadas).
    pub fn invalidate_sessions(&self) {
        self.inner.state().invalidate_sessions();
    }

    /// Cambia el `opr_status` en `cbGetWanIPIntf` de la conexión a internet
    /// de las fixtures (la de la ruta por defecto; `ip2` en las de serie): 1
    /// arriba, 0 abajo.
    pub fn set_wan_up(&self, up: bool) {
        self.inner.state().wan_up = up;
    }

    /// La próxima escritura responde `Result=1` con este `ErrorString`.
    ///
    /// Una llamada con `validation_only=1` (la validación previa que hace la
    /// página WiFi) también lo consume, como cuando el router rechaza la
    /// validación.
    pub fn fail_next_write(&self, err: &str) {
        self.inner.state().fail_next = Some(err.to_owned());
    }

    /// La próxima escritura real responde OK pero no se aplica.
    ///
    /// Las llamadas con `validation_only=1` no lo consumen: nunca aplican
    /// nada, así que el efecto recae en la escritura real que las sigue.
    pub fn ignore_next_write(&self) {
        self.inner.state().ignore_next = true;
    }

    /// Si `on`, la lectura `name` (p. ej. `cbGetTr69Config`) responde
    /// `Result=1` hasta que se desactive.
    pub fn fail_reads(&self, name: &str, on: bool) {
        let mut st = self.inner.state();
        if on {
            st.failing_reads.insert(name.to_owned());
        } else {
            st.failing_reads.remove(name);
        }
    }

    /// Si `on`, la lectura `name` con el parámetro `param=valor` (p. ej. el
    /// punto de acceso 1 de `cbGetWifiAccPt`) responde `Result=1` hasta que
    /// se desactive; con otros parámetros responde como siempre.
    pub fn fail_reads_con(&self, name: &str, param: &str, valor: &str, on: bool) {
        let mut st = self.inner.state();
        let clave = (name.to_owned(), param.to_owned(), valor.to_owned());
        if on {
            st.failing_reads_con.insert(clave);
        } else {
            st.failing_reads_con.remove(&clave);
        }
    }

    /// Tras la próxima escritura real (no de solo validación), la lectura
    /// `name` empieza a fallar como con [`SimControl::fail_reads`] hasta que
    /// se desactive con `fail_reads(name, false)`.
    pub fn fail_reads_after_next_write(&self, name: &str) {
        self.inner.state().fail_reads_after_write = Some(name.to_owned());
    }

    /// La próxima escritura real no recibe respuesta (la petición se queda
    /// colgada; el cliente agota su tiempo de espera). Con `aplicar`, el
    /// router la aplica antes (p. ej. reinicia un servicio y no contesta);
    /// sin él, no aplica nada (se cortó antes de llegar). Las peticiones
    /// siguientes se responden con normalidad.
    pub fn no_answer_next_write(&self, aplicar: bool) {
        let mut st = self.inner.state();
        st.no_answer_next = true;
        if !aplicar {
            st.ignore_next = true;
        }
    }

    /// Las conexiones TCP abiertas hasta ahora dejan de responder, sin
    /// cerrarse: lo que llegue por ellas no tiene respuesta. Las nuevas van
    /// con normalidad. Como un router que rehace su red.
    pub fn cortar_conexiones(&self) {
        crate::conexiones::cortar(&self.inner.epoca);
    }

    /// Las sesiones abiertas hasta ahora (básicas y avanzadas) dejan de
    /// responder: sus peticiones se quedan colgadas para siempre, sin
    /// caducar. Una sesión nueva va con normalidad. Como un router que
    /// rehace su servidor web y no reconoce ni rechaza las de antes.
    pub fn colgar_sesiones(&self) {
        self.inner.state().colgar_sesiones();
    }

    /// Tras responder a la próxima escritura real, el router rehace su red
    /// (como al cambiar el QoS en el router real): corta las conexiones
    /// abiertas ([`SimControl::cortar_conexiones`]) y cuelga las sesiones
    /// ([`SimControl::colgar_sesiones`]). La respuesta de esa escritura sí
    /// llega.
    pub fn rehacer_red_tras_proxima_escritura(&self) {
        self.inner.state().rehacer_red_tras_escritura = true;
    }

    /// La próxima reserva DHCP nueva (`cbDhcpV4SvrPoolSetStatic` con id -1)
    /// se crea dos veces (dos ids nuevos con los mismos valores).
    pub fn create_twice_next_write(&self) {
        self.inner.state().create_twice = true;
    }

    /// Tras responder a la próxima escritura real, el router deja de
    /// responder (como [`SimControl::set_unresponsive`]) hasta que se llame a
    /// `set_unresponsive(false)`.
    pub fn hang_after_next_write(&self) {
        self.inner.state().hang_after_write = HangAfterWrite::Armed;
    }

    /// La escritura real (no de solo validación) número `n` contando desde
    /// ahora (1: la próxima) responde `Result=1` y no se aplica. Se puede
    /// armar varias veces para que fallen varias.
    pub fn fail_write_n(&self, n: usize) {
        let mut st = self.inner.state();
        let objetivo = st.real_writes + n;
        st.fail_write_at.insert(objetivo);
    }

    /// Como [`SimControl::hang_after_next_write`], pero con la escritura real
    /// número `n` contando desde ahora (1: la próxima).
    pub fn hang_after_write_n(&self, n: usize) {
        let mut st = self.inner.state();
        st.hang_at_write = Some(st.real_writes + n);
    }

    /// Tráfico de internet de un equipo en el puerto LAN 4: `rx` bytes de
    /// bajada y `tx` de subida. En `cbGetStatistic` suben la conexión a
    /// internet (rx, tx; `ip2` en las fixtures de serie) y, del lado LAN,
    /// `eth0.4` al revés (lo que baja sale por el puerto: tx). El router real
    /// apenas los cuenta en la WAN (reenvío por hardware); el panel mide en
    /// los puertos LAN.
    pub fn counters_bump(&self, rx: u64, tx: u64) {
        if let Some(wan) = &self.inner.wan {
            self.counters_bump_iface(wan, rx, tx);
        }
        self.counters_bump_iface(LAN_PORT, tx, rx);
    }

    /// Suma bytes a `rx_byte`/`tx_byte` de la interfaz `name` de
    /// `cbGetStatistic`.
    pub fn counters_bump_iface(&self, name: &str, rx: u64, tx: u64) {
        let mut st = self.inner.state();
        let e = st.counters_extra.entry(name.to_owned()).or_default();
        e.0 = e.0.saturating_add(rx);
        e.1 = e.1.saturating_add(tx);
    }

    /// Cambia la contraseña que acepta el login (las sesiones abiertas
    /// siguen valiendo).
    pub fn set_password(&self, password: &str) {
        self.inner.fijar_password(password.to_owned());
    }

    /// El próximo `cbModifyPwd` responde OK sin cambiar nada (el router lo
    /// acepta pero la contraseña sigue siendo la anterior).
    pub fn modify_pwd_sin_efecto(&self) {
        self.inner.state().modify_pwd_sin_efecto = true;
    }

    /// El próximo `cbModifyPwd` responde OK, pero el router tarda
    /// `retraso` en aplicarlo: hasta entonces sigue entrando la anterior y
    /// la nueva no. Lo aplica el primer inicio de sesión después.
    pub fn modify_pwd_con_retraso(&self, retraso: Duration) {
        self.inner.state().modify_pwd_retraso = Some(retraso);
    }

    /// El próximo `cbModifyPwd` responde OK, pero los `inicios` inicios de
    /// sesión básicos siguientes aún no ven la nueva (entra la anterior); la
    /// aplica el que va después. Para probar sin carreras un router que la
    /// aplica justo al acabar el plazo del panel. Manda sobre
    /// `modify_pwd_con_retraso`.
    pub fn modify_pwd_tras_inicios(&self, inicios: u32) {
        self.inner.state().modify_pwd_tras_inicios = Some(inicios);
    }

    /// El inicio de sesión (básico y avanzado) con `password` falla aunque
    /// sea la vigente: simula un formato que el router no acepta al entrar.
    pub fn login_falla_con(&self, password: &str) {
        self.inner.state().login_falla_con = Some(password.to_owned());
    }

    /// Valor actual de `campo` en la lectura `lectura` (sin parámetros), con
    /// lo escrito hasta ahora: el primer nodo que lo tiene. Para las pruebas
    /// que buscan secretos en el HTML.
    pub fn fixture_valor(&self, lectura: &str, campo: &str) -> Option<String> {
        let st = self.inner.state();
        let nodo = read_node(&self.inner, &st, lectura, &[]).ok()?;
        valor_de(&nodo, campo)
    }

    /// Filtros del cortafuegos, con lo escrito hasta ahora.
    pub fn cortafuegos(&self) -> Vec<hgu::cortafuegos::Filtro> {
        self.inner.state().cortafuegos.clone()
    }

    /// Si `on`, la página de la lista del cortafuegos sale sin `var filter`
    /// (no se puede leer) hasta que se desactive.
    pub fn cortafuegos_ilegible(&self, on: bool) {
        self.inner.state().cortafuegos_ilegible = on;
    }

    /// `cbCheckLogin` responde `Result` 21 con `BruteTime`, como el
    /// RTF8316VW con el inicio de sesión bloqueado por intentos.
    pub fn bloquear_inicios(&self, on: bool) {
        self.inner.state().inicios_bloqueados = on;
    }

    /// Llamadas a `cbCheckLogin` (con la sesión básica) desde el arranque.
    pub fn inicios_avanzados(&self) -> u32 {
        self.inner.state().inicios_avanzados
    }

    /// Inicios de sesión básicos rechazados desde el arranque (para contar
    /// los intentos con una contraseña que no vale).
    pub fn inicios_fallidos(&self) -> u32 {
        self.inner.state().inicios_fallidos
    }

    /// La próxima baja de una regla (`item=<FID>|<RID>`) borra el filtro
    /// entero, como si el router hubiera ignorado el `|<RID>`.
    pub fn cortafuegos_proxima_baja_borra_filtro(&self) {
        self.inner.state().cortafuegos_baja_de_mas = Some(None);
    }

    /// La próxima baja de una regla borra también la regla `rid` de su filtro.
    pub fn cortafuegos_proxima_baja_borra_tambien(&self, rid: &str) {
        self.inner.state().cortafuegos_baja_de_mas = Some(Some(rid.to_owned()));
    }

    /// Sustituye la regla `rid` del filtro `fid` por `r` (con el RID de `r`):
    /// otra regla en su lugar, como si alguien la hubiera cambiado.
    pub fn cortafuegos_sustituir(&self, fid: &str, rid: &str, r: hgu::cortafuegos::Regla) {
        let mut st = self.inner.state();
        if let Some(regla) = st
            .cortafuegos
            .iter_mut()
            .filter(|f| f.fid == fid)
            .flat_map(|f| f.reglas.iter_mut())
            .find(|x| x.rid == rid)
        {
            *regla = r;
        }
    }

    /// Pone `campo` = `valor` en la instancia de la lista de `lectura` cuyo
    /// `id_param` vale `id`, como si alguien la hubiera cambiado en la web
    /// del router. `false` si no existe.
    pub fn fijar_en_lista(
        &self,
        lectura: &str,
        id_param: &str,
        id: &str,
        campo: &str,
        valor: &str,
    ) -> bool {
        let mut st = self.inner.state();
        if crate::escrituras::materializar_lista(&self.inner, &mut st, lectura).is_err() {
            return false;
        }
        let Some(n) = st
            .listas
            .get_mut(lectura)
            .and_then(|l| l.nodos.iter_mut().find(|n| n.text_of(id_param) == Some(id)))
        else {
            return false;
        };
        crate::xml::set_child(n, campo, valor);
        true
    }

    /// Una sesión básica abierta (su cookie `_httpdSessionId_`) y el último
    /// `sessionKey` dado, para pedir a mano lo que el cliente pide (y ver la
    /// respuesta en crudo).
    pub fn sesion_basica_y_clave(&self) -> Option<(String, String)> {
        let st = self.inner.state();
        Some((st.basic.iter().next()?.clone(), st.session_key.clone()?))
    }

    /// Como [`SimControl::sesion_basica_y_clave`], con la sesión avanzada:
    /// la cabecera `Cookie` entera y el último `sessionKey` dado.
    pub fn sesion_avanzada_y_clave(&self) -> Option<(String, String)> {
        let st = self.inner.state();
        let cookie = format!(
            "_httpdSessionId_={}; SessionID={}; SessionStatus=Valid",
            st.basic.iter().next()?,
            st.advanced.iter().next()?
        );
        Some((cookie, st.session_key.clone()?))
    }

    /// Contenido de la copia de la configuración que da `cbDownloadConfig`
    /// (en vez del de serie, inventado).
    pub fn fijar_copia(&self, datos: Vec<u8>) {
        self.inner.state().copia_fijada = Some(datos);
    }

    /// Los ficheros de copia descargados (`fileName` de cada
    /// `cbDownloadConfig` que respondió con el fichero), en orden.
    pub fn copias_descargadas(&self) -> Vec<String> {
        self.inner.state().copias_descargadas.clone()
    }

    /// Texto del registro del sistema que sirve `/syslog.log` tras
    /// exportarlo (en vez del de serie).
    pub fn fijar_registro(&self, texto: &str) {
        self.inner.state().registro = Some(texto.to_owned());
    }

    /// Cambia la versión de firmware (`SWVersion`) que da `cbGetSummary`.
    pub fn set_firmware(&self, firmware: &str) {
        self.inner.state().firmware = Some(firmware.to_owned());
    }

    /// Cambia el modelo (`ModelName` y `DeviceModel`) que da `cbGetSummary`.
    pub fn set_modelo(&self, modelo: &str) {
        self.inner.state().modelo = Some(modelo.to_owned());
    }

    /// Escrituras recibidas con `sessionKey` válido, en orden y con sus
    /// parámetros sin el `sessionKey`. No incluye las llamadas de solo
    /// validación (`validation_only=1`). Las de
    /// la UI básica (`GET /cgi-bin/<x>.cmd|.cgi|.wl?…`) aparecen con el
    /// nombre del fichero y los parámetros de la URL (incluido `action`).
    pub fn writes(&self) -> Vec<(String, Vec<(String, String)>)> {
        self.inner.state().writes.clone()
    }

    /// Lecturas avanzadas (`cb*.xml`) recibidas con sesión válida, con sus
    /// parámetros, en orden; también las que fallan con
    /// [`SimControl::fail_reads`].
    pub fn reads(&self) -> Vec<(String, Vec<(String, String)>)> {
        self.inner.state().reads.clone()
    }
}
