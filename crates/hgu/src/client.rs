//! Cliente HTTP del router: sesiones básica y avanzada, reintento y serialización.

use crate::error::{Error, Rechazo};
use crate::fmt::{mess_userpass, page_vars};
use crate::xml::{XmlError, XmlNode, parse_response};
use reqwest::Method;
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::{Mutex, MutexGuard},
    time::Instant,
};

mod contacto;
mod copia;
mod local;
mod por_id;
mod registro;
pub use contacto::{Contacto, EstadoContacto};
pub use copia::{CopiaDeConfiguracion, TOPE_COPIA};
pub use por_id::TOPE_POSICIONES;
pub use registro::{RegistroDelSistema, TOPE_REGISTRO};

/// Lo más que se lee de una respuesta del router (páginas y llamadas
/// `.xml`; la copia y el registro tienen su propio tope): las mayores
/// capturadas no llegan a 64 KiB. Una respuesta mayor es un error y deja de
/// leerse en cuanto pasa el tope.
pub const TOPE_RESPUESTA: usize = 4 * 1024 * 1024;

/// Lecturas seguidas como mucho en un [`Turno`] antes de ceder el cerrojo
/// una vez a quien espera (el sondeo, el gestor de cambios): una tanda
/// larga no los deja sin turno. Un tema de Ajustes hace hasta 5.
pub const LECTURAS_POR_TURNO: usize = 6;

/// Pausa mínima de serie entre peticiones consecutivas al router.
pub const PAUSA_MINIMA: Duration = Duration::from_millis(150);

/// Lo que espera el cliente, de serie, tras un inicio de sesión rechazado
/// antes de volver a intentarlo ([`ClientConfig::pausa_rechazo`]).
pub const PAUSA_RECHAZO: Duration = Duration::from_secs(60);

/// Lo que espera, de serie, si el router tiene bloqueado el inicio de
/// sesión por intentos ([`ClientConfig::pausa_bloqueo`]).
pub const PAUSA_BLOQUEO: Duration = Duration::from_secs(600);

#[derive(Clone)]
pub struct ClientConfig {
    /// URL base, p. ej. `http://192.168.1.1`.
    pub base_url: String,
    pub user: String,
    /// Contraseña del router (nunca se registra).
    pub password: String,
    /// Tiempo máximo por petición (por defecto 15 s).
    pub timeout: Duration,
    /// Pausa mínima entre peticiones consecutivas (por defecto
    /// [`PAUSA_MINIMA`], 150 ms).
    pub min_gap: Duration,
    /// Tras un inicio de sesión rechazado, lo que el cliente espera antes
    /// de volver a intentarlo (por defecto [`PAUSA_RECHAZO`]): entretanto,
    /// las llamadas fallan con el mismo error sin tocar el router. Cada
    /// lectura a demanda no puede ser un intento más: el RTF8316VW bloquea
    /// el inicio de sesión tras varios fallidos seguidos.
    pub pausa_rechazo: Duration,
    /// Lo mismo cuando el router dice que lo tiene bloqueado por intentos
    /// (por defecto [`PAUSA_BLOQUEO`]).
    pub pausa_bloqueo: Duration,
}

impl ClientConfig {
    /// Configuración con los tiempos por defecto.
    pub fn new(base_url: &str, user: &str, password: &str) -> Self {
        Self {
            base_url: base_url.to_owned(),
            user: user.to_owned(),
            password: password.to_owned(),
            timeout: Duration::from_secs(15),
            min_gap: PAUSA_MINIMA,
            pausa_rechazo: PAUSA_RECHAZO,
            pausa_bloqueo: PAUSA_BLOQUEO,
        }
    }
}

impl std::fmt::Debug for ClientConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClientConfig")
            .field("base_url", &self.base_url)
            .field("user", &self.user)
            .field("password", &"***")
            .field("timeout", &self.timeout)
            .field("min_gap", &self.min_gap)
            .finish()
    }
}

#[derive(Default)]
struct State {
    /// `None` mientras el router no está configurado.
    cfg: Option<ClientConfig>,
    cookies: BTreeMap<String, String>,
    basic_ok: bool,
    adv_ok: bool,
    last_request: Option<Instant>,
    /// Mientras hay una [`Exclusiva`]: un error de red no descarta la
    /// sesión (de ella depende la vuelta atrás de quien la tiene).
    conservar_sesion: bool,
    /// El último inicio de sesión rechazado: hasta cuándo no se vuelve a
    /// intentar y con qué motivo (ver [`ClientConfig::pausa_rechazo`]).
    rechazo: Option<(Instant, Rechazo)>,
}

struct Shared {
    http: reqwest::Client,
    /// Espejo de `state.cfg.is_some()` para consultarlo sin esperar el cerrojo.
    configurado: AtomicBool,
    /// Ver [`Client::escrituras`].
    escrituras: AtomicU64,
    /// Ver [`Client::contacto`].
    contacto: std::sync::Mutex<Option<Contacto>>,
    state: Mutex<State>,
}

/// Cliente del router. Barato de clonar; todas las peticiones se serializan.
#[derive(Clone)]
pub struct Client {
    shared: Arc<Shared>,
}

/// Codifica como `encodeURIComponent`.
fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn form_body(params: &[(&str, &str)]) -> String {
    params
        .iter()
        .map(|(k, v)| format!("{}={}", urlencode(k), urlencode(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Para qué es una llamada `.xml`: decide qué es un `Result` 1 a secas con
/// la sesión viva (ver [`Client::call_once`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Uso {
    Lectura,
    Escritura,
}

/// ¿Es un `Result` 1 sin nada más (ni `ErrorString`, ni `Msg`, ni datos)?
/// Así responde el RTF8316VW sin sesión y a una lista vacía.
fn a_secas(node: &XmlNode) -> bool {
    node.text_of("Result") == Some("1") && node.children.iter().all(|c| c.tag == "Result")
}

fn looks_logged_out(body: &str) -> bool {
    body.len() < 1024 && body.contains("te_acceso_router")
}

/// Ruta sin la consulta: los errores nunca muestran `?…` (en la UI básica
/// lleva el `sessionKey` y los valores escritos).
fn sin_consulta(path: &str) -> &str {
    path.split('?').next().unwrap_or(path)
}

/// Error conocido en la respuesta (corta) de una escritura de la UI básica.
fn basic_error(body: &str) -> Option<&'static str> {
    if body.len() >= 1024 {
        return None;
    }
    let b = body.to_lowercase();
    let clave = b.contains("sessionkey") || b.contains("session key");
    let mala = b.contains("no válid") || b.contains("invalid") || b.contains("inválid");
    (clave && mala).then_some("el router rechazó el sessionKey")
}

impl Client {
    /// Crea el cliente; no hace ninguna petición hasta la primera llamada.
    pub fn new(cfg: ClientConfig) -> Client {
        Self::con(Some(cfg))
    }

    /// Cliente sin router: toda llamada da [`Error::NoConfigurado`] y no sale
    /// ninguna petición hasta que se llame a [`Client::reconfigurar`].
    pub fn sin_configurar() -> Client {
        Self::con(None)
    }

    fn con(cfg: Option<ClientConfig>) -> Client {
        // El tiempo máximo se fija aquí y no cambia al reconfigurar.
        let timeout = cfg
            .as_ref()
            .map_or_else(|| ClientConfig::new("", "", "").timeout, |c| c.timeout);
        // Sin conexiones ociosas: cada petición abre la suya. Una conexión
        // guardada que el router cortó en silencio (al rehacer su red, p. ej.
        // tras cambiar el QoS) solo daría un error más; y el router es lento
        // de todos modos.
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .pool_max_idle_per_host(0)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("configuración de reqwest válida");
        Client {
            shared: Arc::new(Shared {
                http,
                configurado: AtomicBool::new(cfg.is_some()),
                escrituras: AtomicU64::new(0),
                contacto: std::sync::Mutex::new(None),
                state: Mutex::new(State {
                    cfg,
                    ..State::default()
                }),
            }),
        }
    }

    /// Cambia URL, usuario y contraseña (y la pausa entre peticiones) y
    /// descarta la sesión y las cookies. Espera a que termine la petición en
    /// curso: toma el mismo cerrojo que todas las llamadas. El tiempo máximo
    /// por petición sigue siendo el del cliente original.
    pub async fn reconfigurar(&self, cfg: ClientConfig) {
        let mut st = self.shared.state.lock().await;
        self.contar_escritura();
        Self::invalidate(&mut st);
        st.last_request = None;
        // Credenciales nuevas: el rechazo de las de antes ya no cuenta.
        st.rechazo = None;
        st.cfg = Some(cfg);
        self.anotar_contacto(None);
        self.shared.configurado.store(true, Ordering::SeqCst);
    }

    /// Contador que cambia con cada escritura (al empezar y al terminar) y
    /// con cada [`Client::reconfigurar`]: lo leído antes de un cambio del
    /// contador puede no ser ya lo que muestra el router. Lo usa la caché de
    /// lecturas del panel.
    pub fn escrituras(&self) -> u64 {
        self.shared.escrituras.load(Ordering::SeqCst)
    }

    fn contar_escritura(&self) {
        self.shared.escrituras.fetch_add(1, Ordering::SeqCst);
    }

    /// Toma el cerrojo para una tanda de lecturas seguidas ([`Turno::call`]):
    /// nadie más (el sondeo, el gestor) llama al router entre ellas. Las
    /// peticiones siguen en serie y con `min_gap`. Tras
    /// [`LECTURAS_POR_TURNO`] lecturas, el turno cede el cerrojo una vez
    /// antes de seguir.
    pub async fn turno(&self) -> Turno<'_> {
        Turno {
            client: self,
            st: Some(self.shared.state.lock().await),
            hechas: 0,
        }
    }

    /// Toma el cerrojo del cliente sin cederlo hasta soltar lo devuelto: nadie
    /// más (el sondeo, el gestor, las páginas) llama al router por este
    /// cliente mientras tanto, así que nadie cierra ni renueva su sesión. Lo
    /// usa el cambio de la contraseña del router, que depende de la sesión
    /// abierta para volver atrás. Las llamadas por este cliente esperan; las
    /// de otro cliente (otra sesión) no.
    pub async fn en_exclusiva(&self) -> Exclusiva<'_> {
        let mut st = self.shared.state.lock().await;
        st.conservar_sesion = true;
        Exclusiva { client: self, st }
    }

    pub fn configurado(&self) -> bool {
        self.shared.configurado.load(Ordering::SeqCst)
    }

    /// Llama a `/cgi-bin/<name>.xml` y devuelve el nodo `<name>`.
    pub async fn call(&self, name: &str, params: &[(&str, &str)]) -> Result<XmlNode, Error> {
        let mut st = self.shared.state.lock().await;
        self.call_locked(&mut st, name, params).await
    }

    /// Obtiene el `sessionKey` de una página (p. ej. `dhcp.asp`).
    pub async fn session_key(&self, page: &str) -> Result<String, Error> {
        let mut st = self.shared.state.lock().await;
        self.session_key_locked(&mut st, page).await
    }

    /// Escritura: obtiene el `sessionKey` de `page` (ya con la sesión
    /// avanzada abierta) y llama a `name` con él. Si la sesión había
    /// caducado, entra de nuevo y repite una vez con un `sessionKey` nuevo:
    /// el de antes no vale en la sesión nueva.
    pub async fn write(
        &self,
        page: &str,
        name: &str,
        params: &[(&str, &str)],
    ) -> Result<XmlNode, Error> {
        let mut st = self.shared.state.lock().await;
        self.contar_escritura();
        let r = self.write_locked(&mut st, page, name, params).await;
        self.contar_escritura();
        r
    }

    async fn write_locked(
        &self,
        st: &mut State,
        page: &str,
        name: &str,
        params: &[(&str, &str)],
    ) -> Result<XmlNode, Error> {
        for attempt in 0..2 {
            if !self.ensure_advanced(st).await? {
                tracing::debug!("{name}: sesión básica caducada (intento {attempt})");
                continue;
            }
            let key = self.session_key_locked(st, page).await?;
            let mut all: Vec<(&str, &str)> = params.to_vec();
            all.push(("sessionKey", &key));
            if let Some(node) = self.call_once(st, name, &all, Uso::Escritura).await? {
                return Ok(node);
            }
            tracing::debug!("{name}: sesión caducada (intento {attempt})");
        }
        Err(Error::SessionExpired(format!(
            "{name}: el router sigue pidiendo iniciar sesión"
        )))
    }

    /// Escritura de la UI básica: obtiene el `sessionKey` de `page` y hace
    /// `GET /cgi-bin/<path>` con `params` y `sessionKey` en la URL (`path`
    /// puede llevar ya su `?action=…`). Los valores van tal cual: ofuscar
    /// las claves (XOR 0x1f) es cosa de quien llama. Si el router pide
    /// iniciar sesión, entra de nuevo y repite una vez con un `sessionKey`
    /// nuevo. Una respuesta de error conocida (`sessionKey` no válido) es
    /// [`Error::CallFailed`]. Devuelve el cuerpo de la respuesta.
    pub async fn basic_write(
        &self,
        page: &str,
        path: &str,
        params: &[(&str, &str)],
    ) -> Result<String, Error> {
        let mut st = self.shared.state.lock().await;
        self.contar_escritura();
        let r = self.basic_write_locked(&mut st, page, path, params).await;
        self.contar_escritura();
        r
    }

    async fn basic_write_locked(
        &self,
        st: &mut State,
        page: &str,
        path: &str,
        params: &[(&str, &str)],
    ) -> Result<String, Error> {
        let path = path.trim_start_matches('/');
        let sep = if path.contains('?') { '&' } else { '?' };
        for _ in 0..2 {
            let key = self.session_key_locked(st, page).await?;
            let mut all: Vec<(&str, &str)> = params.to_vec();
            all.push(("sessionKey", &key));
            let url = format!("/cgi-bin/{path}{sep}{}", form_body(&all));
            let body = self.send(st, Method::GET, &url, None).await?;
            if let Some(error) = basic_error(&body) {
                return Err(Error::CallFailed {
                    name: sin_consulta(path).to_owned(),
                    result: String::new(),
                    error: error.to_owned(),
                });
            }
            if !looks_logged_out(&body) {
                return Ok(body);
            }
            Self::invalidate(st);
        }
        Err(Error::SessionExpired(format!(
            "{}: el router sigue pidiendo iniciar sesión",
            sin_consulta(path)
        )))
    }

    /// Devuelve el HTML de una página básica (reinicia sesión una vez si hace falta).
    pub async fn basic_page(&self, path: &str) -> Result<String, Error> {
        let mut st = self.shared.state.lock().await;
        self.page_locked(&mut st, path).await
    }

    /// Cierra la sesión en el router (si falla, solo se anota) y olvida las
    /// cookies.
    pub async fn logout(&self) {
        let mut st = self.shared.state.lock().await;
        if (st.basic_ok || st.adv_ok)
            && let Err(e) = self
                .send(&mut st, Method::GET, "/cgi-bin/te_logout.cgi", None)
                .await
        {
            tracing::debug!("logout: {e}");
        }
        Self::invalidate(&mut st);
    }

    fn invalidate(st: &mut State) {
        st.cookies.clear();
        st.basic_ok = false;
        st.adv_ok = false;
    }

    async fn call_locked(
        &self,
        st: &mut State,
        name: &str,
        params: &[(&str, &str)],
    ) -> Result<XmlNode, Error> {
        for attempt in 0..2 {
            if !self.ensure_advanced(st).await? {
                tracing::debug!("{name}: sesión básica caducada (intento {attempt})");
                continue;
            }
            if let Some(node) = self.call_once(st, name, params, Uso::Lectura).await? {
                return Ok(node);
            }
            tracing::debug!("{name}: sesión caducada (intento {attempt})");
        }
        Err(Error::SessionExpired(format!(
            "{name}: el router sigue pidiendo iniciar sesión"
        )))
    }

    /// Una llamada con la sesión avanzada ya abierta. `Ok(None)` si el router
    /// pide iniciar sesión otra vez (la sesión queda invalidada).
    ///
    /// El RTF8316VW no responde con la página de entrada cuando la sesión ha
    /// caducado, sino con un `Result` 1 a secas, igual que a la lectura de
    /// una lista vacía. Ante esa respuesta se pregunta por la sesión
    /// ([`Client::sesion_viva`]): caducada, se invalida y se repite; viva, en
    /// una lectura es una lista vacía (el nodo, sin instancias) y en una
    /// escritura, un fallo como cualquier otro.
    async fn call_once(
        &self,
        st: &mut State,
        name: &str,
        params: &[(&str, &str)],
        uso: Uso,
    ) -> Result<Option<XmlNode>, Error> {
        let path = format!("/cgi-bin/{name}.xml");
        let raw = self
            .send(st, Method::POST, &path, Some(form_body(params)))
            .await?;
        if looks_logged_out(&raw) {
            Self::invalidate(st);
            return Ok(None);
        }
        match parse_response(name, &raw) {
            Ok(node) if node.result_ok() => Ok(Some(node)),
            Ok(node) if a_secas(&node) && !self.sesion_viva(st, name).await? => {
                tracing::debug!("{name}: Result 1 a secas y sin sesión");
                Self::invalidate(st);
                Ok(None)
            }
            Ok(node) if a_secas(&node) && uso == Uso::Lectura => Ok(Some(node)),
            // El texto del error: `ErrorString` o, si no viene, `Msg` (como
            // responde el router a un alta de usuario que no acepta).
            Ok(node) => Err(Error::CallFailed {
                name: name.to_owned(),
                result: node.text_of("Result").unwrap_or("").to_owned(),
                error: node
                    .text_of("ErrorString")
                    .filter(|e| !e.is_empty())
                    .or_else(|| node.text_of("Msg"))
                    .unwrap_or("")
                    .to_owned(),
            }),
            Err(XmlError::NotResponse) => {
                Self::invalidate(st);
                Ok(None)
            }
            Err(e) => Err(Error::Unexpected(format!("{name}: {e}"))),
        }
    }

    /// ¿Sigue viva la sesión, tras un `Result` 1 a secas de `de`? Lo dice
    /// `cbGetSummary`, que con sesión siempre trae datos. Si la respuesta a
    /// secas era la suya, no hace falta preguntar: no hay sesión.
    async fn sesion_viva(&self, st: &mut State, de: &str) -> Result<bool, Error> {
        const SONDA: &str = "cbGetSummary";
        if de == SONDA {
            return Ok(false);
        }
        let raw = self
            .send(
                st,
                Method::POST,
                &format!("/cgi-bin/{SONDA}.xml"),
                Some(String::new()),
            )
            .await?;
        if looks_logged_out(&raw) {
            return Ok(false);
        }
        Ok(parse_response(SONDA, &raw).is_ok_and(|n| n.result_ok()))
    }

    async fn page_locked(&self, st: &mut State, path: &str) -> Result<String, Error> {
        self.pagina_con_tope(st, path, None)
            .await
            .map(|(texto, _)| texto)
    }

    /// Como [`Client::page_locked`], con el `tope` de [`Client::enviar`].
    async fn pagina_con_tope(
        &self,
        st: &mut State,
        path: &str,
        tope: Option<usize>,
    ) -> Result<(String, bool), Error> {
        let path = if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        for _ in 0..2 {
            self.ensure_basic(st).await?;
            let body = self.enviar(st, Method::GET, &path, None, tope).await?;
            if !looks_logged_out(&body.0) {
                return Ok(body);
            }
            Self::invalidate(st);
        }
        Err(Error::SessionExpired(format!(
            "{path}: el router sigue pidiendo iniciar sesión"
        )))
    }

    /// El `sessionKey` de `page`: su `var sessionKey` o, si no lo trae, su
    /// `var sessKey` (las páginas del cortafuegos solo traen este).
    async fn session_key_locked(&self, st: &mut State, page: &str) -> Result<String, Error> {
        let html = self.page_locked(st, page).await?;
        let mut vars = page_vars(&html);
        vars.remove("sessionKey")
            .or_else(|| vars.remove("sessKey"))
            .ok_or_else(|| Error::Unexpected(format!("{page}: no contiene sessionKey")))
    }

    /// Error (sin tocar el router) si el último inicio de sesión se
    /// rechazó hace menos de su pausa ([`ClientConfig::pausa_rechazo`]).
    fn frenado(st: &mut State) -> Result<(), Error> {
        match st.rechazo {
            Some((hasta, motivo)) if Instant::now() < hasta => Err(Error::Auth(motivo)),
            _ => {
                st.rechazo = None;
                Ok(())
            }
        }
    }

    /// Anota un inicio de sesión rechazado por `motivo` y da su error: no
    /// se vuelve a intentar hasta pasada su pausa.
    fn rechazar(&self, st: &mut State, motivo: Rechazo) -> Error {
        let cfg = st.cfg.as_ref();
        let pausa = if motivo == Rechazo::Bloqueado {
            cfg.map_or(PAUSA_BLOQUEO, |c| c.pausa_bloqueo)
        } else {
            cfg.map_or(PAUSA_RECHAZO, |c| c.pausa_rechazo)
        };
        st.rechazo = Some((Instant::now() + pausa, motivo));
        self.anotar_contacto(Some(EstadoContacto::Rechaza));
        Error::Auth(motivo)
    }

    async fn ensure_basic(&self, st: &mut State) -> Result<(), Error> {
        if st.basic_ok {
            return Ok(());
        }
        Self::frenado(st)?;
        let (user, password) = {
            let cfg = st.cfg.as_ref().ok_or(Error::NoConfigurado)?;
            (cfg.user.clone(), cfg.password.clone())
        };
        self.login_basico(st, &user, &password).await
    }

    /// Inicio de sesión básico (`te_acceso_router.cgi`) con `usuario` y
    /// `contrasena` (en claro; viajan con [`mess_userpass`]). En el router
    /// real solo vale el usuario fijo de la web: su formulario no tiene
    /// campo de usuario.
    async fn login_basico(
        &self,
        st: &mut State,
        usuario: &str,
        contrasena: &str,
    ) -> Result<(), Error> {
        tracing::debug!("login básico");
        let (user, password) = (mess_userpass(usuario), mess_userpass(contrasena));
        self.send(st, Method::GET, "/", None).await?;
        let body = form_body(&[
            ("curWebPage", "/te_wifi.asp"),
            ("loginUsername", &user),
            ("loginPassword", &password),
        ]);
        let resp = self
            .send(
                st,
                Method::POST,
                "/cgi-bin/te_acceso_router.cgi",
                Some(body),
            )
            .await?;
        if resp.contains("location.href = \"/te_wifi.asp\"") {
            st.basic_ok = true;
            Ok(())
        } else {
            Err(self.rechazar(st, Rechazo::Credenciales))
        }
    }

    /// `Ok(false)`: la sesión básica había caducado (ya invalidada); hay que reintentar.
    async fn ensure_advanced(&self, st: &mut State) -> Result<bool, Error> {
        if st.adv_ok {
            return Ok(true);
        }
        Self::frenado(st)?;
        self.ensure_basic(st).await?;
        let (user, password) = {
            let cfg = st.cfg.as_ref().ok_or(Error::NoConfigurado)?;
            (cfg.user.clone(), cfg.password.clone())
        };
        self.login_avanzado(st, &user, &password).await
    }

    /// Inicio de sesión avanzado (`cbCheckLogin`) con `usuario` y
    /// `contrasena` (en claro; viajan con [`mess_userpass`]), sobre la
    /// sesión básica que ya haya. `Ok(false)`: la básica había caducado (ya
    /// invalidada). Un usuario o una contraseña que no valen (el router
    /// real responde `Result=4`) dan `Auth`, y también el bloqueo por
    /// intentos (`Result` 21, con los segundos o minutos que quedan en
    /// `BruteTime`) y la sesión ya abierta (`Result` 22) del RTF8316VW,
    /// cada uno con su motivo. Ninguno se reintenta hasta pasada su pausa.
    async fn login_avanzado(
        &self,
        st: &mut State,
        usuario: &str,
        contrasena: &str,
    ) -> Result<bool, Error> {
        tracing::debug!("login avanzado");
        let (user, password) = (mess_userpass(usuario), mess_userpass(contrasena));
        let body = form_body(&[
            ("rqUsername", &user),
            ("rqPasswd", &password),
            ("rqTimeout", "600"),
        ]);
        let raw = self
            .send(st, Method::POST, "/cgi-bin/cbCheckLogin.xml", Some(body))
            .await?;
        let node = match parse_response("cbCheckLogin", &raw) {
            Ok(n) => n,
            Err(XmlError::NotResponse) => {
                Self::invalidate(st);
                return Ok(false);
            }
            Err(e) => return Err(Error::Unexpected(format!("cbCheckLogin: {e}"))),
        };
        if !node.result_ok() {
            Self::invalidate(st);
            let motivo = match node.text_of("Result") {
                Some("21") => {
                    tracing::warn!(
                        brute_time = node.text_of("BruteTime").unwrap_or_default(),
                        "el router tiene bloqueado el inicio de sesión por intentos"
                    );
                    Rechazo::Bloqueado
                }
                Some("22") => Rechazo::OtraSesion,
                _ => Rechazo::Credenciales,
            };
            return Err(self.rechazar(st, motivo));
        }
        let sid = node
            .text_of("SessionID")
            .filter(|s| !s.is_empty())
            .ok_or_else(|| Error::Unexpected("cbCheckLogin sin SessionID".into()))?;
        st.cookies.insert("SessionID".into(), sid.to_owned());
        st.cookies.insert("SessionStatus".into(), "Valid".into());
        st.cookies.insert("LoginName".into(), urlencode(&user));
        st.cookies.insert("TimeOut".into(), "600".into());
        st.adv_ok = true;
        Ok(true)
    }

    /// Una petición HTTP: respeta `min_gap`, envía las cookies y guarda las nuevas.
    async fn send(
        &self,
        st: &mut State,
        method: Method,
        path: &str,
        body: Option<String>,
    ) -> Result<String, Error> {
        self.enviar(st, method, path, body, None)
            .await
            .map(|(texto, _)| texto)
    }

    /// Como [`Client::send`]; con `tope`, del cuerpo se guardan como mucho
    /// sus últimos `tope` bytes (más un trozo) mientras llega, y el segundo
    /// valor dice si se dejó algo fuera. Sin `tope`, un cuerpo mayor que
    /// [`TOPE_RESPUESTA`] es un error.
    async fn enviar(
        &self,
        st: &mut State,
        method: Method,
        path: &str,
        body: Option<String>,
        tope: Option<usize>,
    ) -> Result<(String, bool), Error> {
        let req = self.peticion(st, method, path, body).await?;
        let result = async {
            let resp = req.send().await?;
            let set = cookies_nuevas(&resp);
            let status = resp.status();
            let text = match tope {
                None => {
                    let (datos, excedido) = copia::con_tope(resp, TOPE_RESPUESTA).await?;
                    (String::from_utf8_lossy(&datos).into_owned(), excedido)
                }
                Some(tope) => registro::cola(resp, tope).await?,
            };
            Ok::<_, reqwest::Error>((status, set, text))
        }
        .await;
        let (texto, excedido) = self.recibido(st, path, result)?;
        if excedido && tope.is_none() {
            return Err(Error::Unexpected(format!(
                "{}: la respuesta es demasiado grande (más de {} MiB)",
                sin_consulta(path),
                TOPE_RESPUESTA / (1024 * 1024)
            )));
        }
        Ok((texto, excedido))
    }

    /// La petición `method` a `path`, con las cookies de la sesión, tras
    /// esperar `min_gap` desde la anterior.
    async fn peticion(
        &self,
        st: &mut State,
        method: Method,
        path: &str,
        body: Option<String>,
    ) -> Result<reqwest::RequestBuilder, Error> {
        let (base_url, min_gap) = {
            let cfg = st.cfg.as_ref().ok_or(Error::NoConfigurado)?;
            (cfg.base_url.trim_end_matches('/').to_owned(), cfg.min_gap)
        };
        if let Some(last) = st.last_request {
            let wait = min_gap.saturating_sub(last.elapsed());
            if !wait.is_zero() {
                tokio::time::sleep(wait).await;
            }
        }
        let url = format!("{base_url}{path}");
        let mut req = self
            .shared
            .http
            .request(method, &url)
            .header("X-Requested-With", "XMLHttpRequest");
        if !st.cookies.is_empty() {
            let cookie = st
                .cookies
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("; ");
            req = req.header("Cookie", cookie);
        }
        if let Some(b) = body {
            // Explícito: con un cuerpo vacío hyper no envía `Content-Length` y
            // el micro_httpd del router responde 400 a ese POST.
            req = req
                .header("Content-Type", "application/x-www-form-urlencoded")
                .header("Content-Length", b.len())
                .body(b);
        }
        Ok(req)
    }

    /// Lo que queda de una petición: anota el contacto, guarda las cookies
    /// nuevas y da el cuerpo leído o el error (un error de red descarta la
    /// sesión; un 4xx o 5xx es [`Error::Unexpected`] sin la consulta).
    fn recibido<T>(
        &self,
        st: &mut State,
        path: &str,
        result: Result<(reqwest::StatusCode, Vec<String>, T), reqwest::Error>,
    ) -> Result<T, Error> {
        st.last_request = Some(Instant::now());
        let (status, set, cuerpo) = match result {
            Ok(r) => {
                self.anotar_contacto(Some(EstadoContacto::Responde));
                r
            }
            Err(e) => {
                self.anotar_contacto(Some(EstadoContacto::SinRespuesta));
                // Nada de lo que no respondió vale para la petición
                // siguiente: la sesión (y sus cookies) se descarta y la
                // siguiente vuelve a entrar. Un router que rehízo su red o su
                // servidor web pudo perder la sesión sin decirlo; mantenerla
                // viva con el sondeo la haría fallar para siempre.
                if !st.conservar_sesion {
                    Self::invalidate(st);
                }
                return Err(Error::Network(contacto::cadena(e)));
            }
        };
        for c in set {
            if let Some((k, v)) = c.split(';').next().and_then(|nv| nv.split_once('=')) {
                st.cookies.insert(k.trim().to_owned(), v.trim().to_owned());
            }
        }
        if status.is_client_error() || status.is_server_error() {
            return Err(Error::Unexpected(format!(
                "{}: HTTP {status}",
                sin_consulta(path)
            )));
        }
        Ok(cuerpo)
    }
}

/// Las cabeceras `Set-Cookie` de `resp`.
fn cookies_nuevas(resp: &reqwest::Response) -> Vec<String> {
    resp.headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok().map(str::to_owned))
        .collect()
}

/// Turno del cerrojo del cliente para una tanda de lecturas seguidas (ver
/// [`Client::turno`]). Lo suelta al soltarse.
pub struct Turno<'a> {
    client: &'a Client,
    /// Siempre `Some` fuera de [`Turno::call`].
    st: Option<MutexGuard<'a, State>>,
    /// Lecturas desde que se tomó el cerrojo por última vez.
    hechas: usize,
}

impl Turno<'_> {
    /// Como [`Client::call`], dentro del turno. Cada
    /// [`LECTURAS_POR_TURNO`] lecturas cede el cerrojo y espera a volver a
    /// tenerlo (el `Mutex` de tokio es justo: pasa antes quien esperaba).
    pub async fn call(&mut self, name: &str, params: &[(&str, &str)]) -> Result<XmlNode, Error> {
        self.ceder_si_toca().await;
        let st = self.st.as_mut().expect("el turno tiene el cerrojo");
        self.client.call_locked(st, name, params).await
    }

    /// Como [`Client::basic_page`], dentro del turno (cuenta como una
    /// lectura más de [`LECTURAS_POR_TURNO`]).
    pub async fn pagina(&mut self, path: &str) -> Result<String, Error> {
        self.ceder_si_toca().await;
        let st = self.st.as_mut().expect("el turno tiene el cerrojo");
        self.client.page_locked(st, path).await
    }

    /// Cuenta una lectura y, cada [`LECTURAS_POR_TURNO`], cede el cerrojo y
    /// espera a volver a tenerlo.
    async fn ceder_si_toca(&mut self) {
        if self.hechas >= LECTURAS_POR_TURNO {
            self.st = None;
            self.st = Some(self.client.shared.state.lock().await);
            self.hechas = 0;
        }
        self.hechas += 1;
    }
}

/// El cerrojo del cliente, sin ceder (ver [`Client::en_exclusiva`]).
pub struct Exclusiva<'a> {
    client: &'a Client,
    st: MutexGuard<'a, State>,
}

impl Drop for Exclusiva<'_> {
    fn drop(&mut self) {
        self.st.conservar_sesion = false;
    }
}

impl Exclusiva<'_> {
    /// Como [`Client::write`], con el cerrojo ya tomado.
    pub async fn write(
        &mut self,
        page: &str,
        name: &str,
        params: &[(&str, &str)],
    ) -> Result<XmlNode, Error> {
        self.client.contar_escritura();
        let r = self
            .client
            .write_locked(&mut self.st, page, name, params)
            .await;
        self.client.contar_escritura();
        r
    }
}
