//! Server functions de «Ajustes del panel» (`/panel`: idioma, zona horaria y
//! usuarios del panel), de «Configuración del router → Conexión con el
//! router» (`/router/connection`: credenciales del router, confirmación del
//! firmware y red detectada, con la conexión a internet elegida a mano).
//!
//! Todas exigen sesión. Las delicadas (cambiar las credenciales del router,
//! confirmar el firmware, elegir la conexión a internet, volver a detectar
//! la red y todo lo de usuarios) exigen además haber vuelto a escribir la
//! contraseña del panel en los últimos 5 minutos ([`reautenticar`]); sin
//! eso responden 401 con [`crate::auth::ERROR_REAUTENTICACION`]. La
//! contraseña del router solo sale del servidor hacia «Conexión con el
//! router» al pulsar el ojo y con reautenticación reciente.

use crate::ui::charts::Zona;
use ::i18n::Idioma;
use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};

pub use crate::instalar::{InfoRouter, ResumenRed};

/// Lo más largo de un nombre de conexión que se repite en un error.
pub const MAX_NOMBRE_CONEXION: usize = 32;
/// Zona horaria por defecto (sin guardar): la peninsular.
pub const ZONA_POR_DEFECTO: &str = "Europe/Madrid";

/// Router configurado (sin la contraseña).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouterPanel {
    pub url: String,
    pub usuario: String,
}

/// Idioma por defecto de la instancia: el de quien no ha elegido uno con el
/// selector del menú. Sin fijar, cada navegador pide el suyo
/// (`Accept-Language`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdiomaPorDefecto {
    #[default]
    Navegador,
    Fijo(Idioma),
}

impl IdiomaPorDefecto {
    /// El idioma fijado, si lo hay.
    pub fn fijo(self) -> Option<Idioma> {
        match self {
            IdiomaPorDefecto::Navegador => None,
            IdiomaPorDefecto::Fijo(i) => Some(i),
        }
    }
}

/// Todo lo que muestran «Ajustes del panel» y «Configuración del router →
/// Conexión con el router». Nunca lleva la contraseña del router.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AjustesPanel {
    pub router: RouterPanel,
    pub solo_lectura: bool,
    /// El router es de un modelo comprobado a medias (escribe solo una
    /// parte): se dice junto al modo.
    #[serde(default)]
    pub modelo_parcial: Option<crate::validacion_real::ModeloParcial>,
    /// Firmware de la última lectura del router.
    pub firmware: Option<String>,
    pub idioma: IdiomaPorDefecto,
    pub zona_horaria: String,
    pub usuarios: Vec<String>,
    /// Usuario de la sesión.
    pub yo: String,
    /// Red del router detectada.
    pub red: Option<ResumenRed>,
    /// Conexión a internet elegida a mano (manda sobre la detectada mientras
    /// exista en el router).
    pub wan_manual: Option<String>,
    /// Conexiones WAN del router (`name` de `cbGetWanIPIntf`) de la última
    /// lectura del sondeo, para elegir la de internet a mano. Sin lectura aún,
    /// solo las que conoce el panel (la detectada y la elegida a mano).
    pub conexiones: Vec<String>,
}

/// Parámetros de la instancia que se guardan: solo los presentes (`Some`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CamposInstancia {
    #[serde(default)]
    pub idioma: Option<IdiomaPorDefecto>,
    #[serde(default)]
    pub zona_horaria: Option<String>,
}

/// Zona horaria `Europe/Madrid`, `Atlantic/Canary`, `UTC` o `UTC±HH:MM` (ver
/// [`Zona::desde_texto`]), sin espacios; vacía, la peninsular. `None` si no
/// vale.
#[cfg(any(test, feature = "ssr"))]
fn normalizar_zona(z: &str) -> Option<String> {
    let z = z.trim();
    if z.is_empty() {
        Some(ZONA_POR_DEFECTO.to_owned())
    } else {
        Zona::desde_texto(z).map(|z| z.codigo())
    }
}

/// MAC con `:`, `-`, `.` o sin separadores, en minúsculas y con `:`.
pub fn normalizar_mac(m: &str) -> Option<String> {
    let hex: String = m
        .chars()
        .filter(|c| !matches!(c, ':' | '-' | '.'))
        .collect();
    if hex.len() != 12 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let hex = hex.to_ascii_lowercase();
    Some(
        hex.as_bytes()
            .chunks(2)
            .map(|p| std::str::from_utf8(p).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(":"),
    )
}

/// Desfases fijos que ofrece la página en «Otra»: los que están en uso, de
/// `UTC-12:00` a `UTC+14:00` (sin `UTC`, que tiene opción propia).
pub fn desfases_fijos() -> Vec<String> {
    const DESFASES: &[i32] = &[
        -720, -660, -600, -570, -540, -480, -420, -360, -300, -240, -210, -180, -120, -60, 60, 120,
        180, 210, 240, 270, 300, 330, 345, 360, 390, 420, 480, 525, 540, 570, 600, 630, 660, 720,
        765, 780, 840,
    ];
    DESFASES
        .iter()
        .map(|&d| Zona::Fija(d * 60).codigo())
        .collect()
}

/// Todo lo de la página (sin la contraseña del router).
#[server(endpoint = "get_panel_settings", input = Json)]
pub async fn leer_panel() -> Result<AjustesPanel, ServerFnError> {
    servidor::leer().await
}

/// Datos iniciales de la conexión. La contraseña nunca viaja en el HTML.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConexionRouter {
    pub ajustes: AjustesPanel,
    pub cambio_comprobado: bool,
    pub modelo_probado: bool,
}

/// El ojo solicita la contraseña solo cuando el usuario decide verla.
#[server(endpoint = "reveal_router_password", input = Json)]
pub async fn ver_contrasena_router() -> Result<String, ServerFnError> {
    servidor::ver_contrasena().await
}

#[server(endpoint = "get_router_connection", input = Json)]
pub async fn leer_conexion_router() -> Result<ConexionRouter, ServerFnError> {
    servidor::leer_conexion().await
}

/// Prueba unas credenciales del router sin guardarlas. Sin `contrasena`
/// (el campo sin tocar), la guardada.
#[server(endpoint = "test_router_connection", input = Json)]
pub async fn probar_router(
    url: String,
    usuario: String,
    #[server(default)] contrasena: Option<String>,
) -> Result<InfoRouter, ServerFnError> {
    let (state, _) = servidor::preparar().await?;
    let contrasena = servidor::contrasena_o_guardada(&state, &url, &usuario, contrasena).await?;
    crate::instalar::servidor::probar(&state, &url, &usuario, &contrasena)
        .await
        .map(|(info, _)| info)
}

/// Prueba las credenciales del router y, si entran, las guarda y el panel
/// pasa a usarlas. Sin `contrasena` (el campo sin tocar), se queda la
/// guardada. No con un cambio en curso. Exige reautenticación.
#[server(endpoint = "save_router_connection", input = Json)]
pub async fn guardar_router(
    url: String,
    usuario: String,
    #[server(default)] contrasena: Option<String>,
) -> Result<InfoRouter, ServerFnError> {
    let (state, _) = servidor::preparar_delicada().await?;
    let contrasena = servidor::contrasena_o_guardada(&state, &url, &usuario, contrasena).await?;
    crate::instalar::servidor::guardar(&state, &url, &usuario, &contrasena).await
}

/// Guarda las credenciales del router sin probarlas (el router bloquea el
/// inicio de sesión o no responde ahora): el panel las usa en cuanto el
/// router le deje entrar. Sin `contrasena` (el campo sin tocar), se queda
/// la guardada. No con un cambio en curso. Exige reautenticación.
#[server(endpoint = "save_router_connection_unchecked", input = Json)]
pub async fn guardar_router_sin_comprobar(
    url: String,
    usuario: String,
    #[server(default)] contrasena: Option<String>,
) -> Result<(), ServerFnError> {
    let (state, _) = servidor::preparar_delicada().await?;
    let contrasena = servidor::contrasena_o_guardada(&state, &url, &usuario, contrasena).await?;
    crate::instalar::servidor::guardar_sin_comprobar(&state, &url, &usuario, &contrasena).await
}

/// Elige a mano la conexión a internet (una de [`AjustesPanel::conexiones`])
/// o, con `None`, vuelve a la detectada. Cambia la conexión que vigila la red
/// de seguridad del gestor de cambios: no con un cambio en curso. Exige
/// reautenticación.
#[server(endpoint = "save_wan", input = Json)]
pub async fn guardar_wan(manual: Option<String>) -> Result<(), ServerFnError> {
    servidor::guardar_wan(manual).await
}

/// Vuelve a detectar la red del router ahora y devuelve lo detectado. No con
/// un cambio en curso. Exige reautenticación.
#[server(endpoint = "redetect_network", input = Json)]
pub async fn redetectar() -> Result<ResumenRed, ServerFnError> {
    servidor::redetectar().await
}

/// Guarda los parámetros de la instancia (validados).
#[server(endpoint = "save_instance_settings", input = Json)]
pub async fn guardar_instancia(campos: CamposInstancia) -> Result<CamposInstancia, ServerFnError> {
    servidor::guardar_instancia(campos).await
}

/// Confirma el firmware del router aunque no esté probado: quita el modo
/// solo lectura. Exige reautenticación.
#[server(endpoint = "confirm_firmware", input = Json)]
pub async fn confirmar_firmware() -> Result<(), ServerFnError> {
    servidor::confirmar_firmware().await
}

/// Da de alta un usuario del panel. Exige reautenticación.
#[server(endpoint = "create_panel_user", input = Json)]
pub async fn crear_usuario(usuario: String, contrasena: String) -> Result<(), ServerFnError> {
    servidor::crear_usuario(usuario, contrasena).await
}

/// Borra un usuario del panel (nunca el último ni el propio). Exige
/// reautenticación.
#[server(endpoint = "delete_panel_user", input = Json)]
pub async fn borrar_usuario(usuario: String) -> Result<(), ServerFnError> {
    servidor::borrar_usuario(usuario).await
}

/// Cambia la contraseña de un usuario del panel y cierra sus sesiones; si es
/// el propio, la respuesta trae una sesión nueva. Exige reautenticación.
#[server(endpoint = "change_panel_password", input = Json)]
pub async fn cambiar_contrasena(usuario: String, contrasena: String) -> Result<(), ServerFnError> {
    servidor::cambiar_contrasena(usuario, contrasena).await
}

/// Vuelve a pedir la contraseña del panel (mismo freno que el login) y abre
/// la ventana de 5 minutos de las operaciones delicadas.
#[server(endpoint = "reauthenticate", input = Json)]
pub async fn reautenticar(contrasena: String) -> Result<(), ServerFnError> {
    servidor::preparar().await?;
    crate::auth::reautenticar_sesion(&contrasena).await
}

#[cfg(feature = "ssr")]
pub(crate) mod servidor {
    use super::*;
    use crate::{
        auth::{self, UserError},
        changes::Reserva,
        instalar::servidor::{fallo, interno},
        instancia::{self, claves},
        state::AppState,
        t,
    };
    use axum::http::{HeaderValue, StatusCode, header};
    use leptos_axum::ResponseOptions;
    use serde_json::Value;

    /// Respuesta `no-store` y estado del panel.
    fn estado() -> Result<AppState, ServerFnError> {
        if let Some(resp) = use_context::<ResponseOptions>() {
            resp.insert_header(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        }
        use_context::<AppState>().ok_or_else(|| interno("falta el estado del panel"))
    }

    /// Estado del panel y usuario de la sesión (401 sin ella). La respuesta
    /// va con `no-store`.
    pub(crate) async fn preparar() -> Result<(AppState, auth::User), ServerFnError> {
        let state = estado()?;
        Ok((state, auth::require_user().await?))
    }

    /// Como [`preparar`], con la ventana de reautenticación abierta.
    pub(crate) async fn preparar_delicada() -> Result<(AppState, auth::User), ServerFnError> {
        let state = estado()?;
        Ok((state, auth::require_reauth().await?))
    }

    /// Texto guardado no vacío.
    pub(crate) fn texto(db: Option<Value>) -> Option<String> {
        match db {
            Some(Value::String(s)) if !s.is_empty() => Some(s),
            _ => None,
        }
    }

    pub(super) async fn leer() -> Result<AjustesPanel, ServerFnError> {
        let (state, yo) = preparar().await?;
        let yo = yo.username;
        let db = &state.db;
        let router = instancia::leer_credenciales(db, &state.history_key)
            .await
            .map_err(interno)?
            .map(|c| RouterPanel {
                url: c.url,
                usuario: c.usuario,
            })
            .unwrap_or_default();
        let usuarios: Vec<String> = sqlx::query_scalar("SELECT username FROM users ORDER BY id")
            .fetch_all(db)
            .await
            .map_err(interno)?;
        let foto = state.poller.latest();
        let firmware = foto
            .as_ref()
            .map(|s| s.summary.firmware.clone())
            .filter(|f| !f.is_empty());
        // Sin lectura del sondeo aún, las que se conocen aquí (la detectada y
        // la elegida a mano): nunca se pregunta al router desde la página
        // (con el router caído la retrasaría, y con credenciales malas
        // sumaría intentos de entrada).
        let mut conexiones: Vec<String> = match &foto {
            Some(s) => s.wan.iter().map(|w| w.name.clone()).collect(),
            None => state
                .red()
                .and_then(|r| r.wan)
                .into_iter()
                .chain(state.wan_manual())
                .collect(),
        };
        conexiones.sort();
        conexiones.dedup();
        // Sin fijar (o quitado), el del navegador: nunca «español» por omisión,
        // que la página no seguiría.
        let idioma = instancia::leer(db, claves::IDIOMA)
            .await
            .and_then(|v| serde_json::from_value::<Idioma>(v).ok())
            .map_or(IdiomaPorDefecto::Navegador, IdiomaPorDefecto::Fijo);
        Ok(AjustesPanel {
            router,
            solo_lectura: instancia::solo_lectura(db).await,
            modelo_parcial: crate::validacion_real::modelo_parcial(&state.catalogo),
            firmware,
            idioma,
            zona_horaria: texto(instancia::leer(db, claves::ZONA_HORARIA).await)
                .and_then(|z| Zona::desde_texto(&z))
                .unwrap_or_default()
                .codigo(),
            usuarios,
            yo,
            red: state.red().as_ref().map(ResumenRed::from),
            wan_manual: state.wan_manual(),
            conexiones,
        })
    }

    pub(super) async fn leer_conexion() -> Result<ConexionRouter, ServerFnError> {
        let ajustes = leer().await?;
        let state = estado()?;
        Ok(ConexionRouter {
            ajustes,
            modelo_probado: state
                .catalogo
                .modelo_leido()
                .is_some_and(|m| instancia::modelo_probado(&m)),
            cambio_comprobado: crate::contrasena_router::servidor::comprobada(&state),
        })
    }

    pub(super) async fn ver_contrasena() -> Result<String, ServerFnError> {
        let (state, _) = preparar_delicada().await?;
        Ok(instancia::leer_credenciales(&state.db, &state.history_key)
            .await
            .map_err(interno)?
            .map(|c| c.contrasena)
            .unwrap_or_default())
    }

    /// `contrasena` si llegó; si no (el campo sin tocar), la guardada, pero
    /// solo para la misma dirección y el mismo usuario que tiene guardados:
    /// la contraseña guardada no se manda a otro sitio ni con otro usuario.
    /// Con otros, 400 pidiendo que se escriba.
    pub(super) async fn contrasena_o_guardada(
        state: &AppState,
        url: &str,
        usuario: &str,
        contrasena: Option<String>,
    ) -> Result<String, ServerFnError> {
        if let Some(c) = contrasena {
            return Ok(c);
        }
        let guardadas = instancia::leer_credenciales(&state.db, &state.history_key)
            .await
            .map_err(interno)?;
        match guardadas {
            Some(c)
                if crate::instalar::servidor::validar_url(url).as_deref() == Some(&*c.url)
                    && c.usuario == usuario =>
            {
                Ok(c.contrasena)
            }
            _ => Err(fallo(
                StatusCode::BAD_REQUEST,
                t!("router-error-escribe-contrasena"),
            )),
        }
    }

    /// Estado del panel (con reautenticación) y el gestor de cambios
    /// apartado: 409 con un cambio en curso o mientras se retoman los del
    /// arranque. Para lo que cambia la conexión que vigila su red de
    /// seguridad.
    async fn preparar_red() -> Result<(AppState, Option<Reserva>), ServerFnError> {
        let (state, _) = preparar_delicada().await?;
        let reserva = state
            .cambios()
            .map(|m| m.excluir_cambios())
            .transpose()
            .map_err(|_| fallo(StatusCode::CONFLICT, t!("router-error-cambio-en-curso")))?;
        Ok((state, reserva))
    }

    pub(super) async fn guardar_wan(manual: Option<String>) -> Result<(), ServerFnError> {
        let (state, _reserva) = preparar_red().await?;
        let manual = manual
            .map(|m| m.trim().to_owned())
            .filter(|m| !m.is_empty());
        if let Some(m) = &manual {
            let conns = hgu::read::wan(&state.hgu).await.map_err(|e| {
                fallo(
                    StatusCode::BAD_GATEWAY,
                    t!(
                        "instalar-error-router",
                        error = crate::changes::Motivo::de_router(&e).texto()
                    ),
                )
            })?;
            if !conns.iter().any(|c| &c.name == m) {
                return Err(fallo(
                    StatusCode::BAD_REQUEST,
                    t!(
                        "router-error-conexion-no-existe",
                        nombre = nombre_para_mostrar(m)
                    ),
                ));
            }
        }
        let valor = manual.clone().map_or(Value::Null, Value::String);
        instancia::escribir(&state.db, claves::WAN_MANUAL, &valor)
            .await
            .map_err(interno)?;
        state.red_actual().fijar_manual(manual.clone());
        match &manual {
            Some(m) => tracing::info!("conexión a internet elegida a mano: {m}"),
            None => tracing::info!("conexión a internet: la detectada"),
        }
        Ok(())
    }

    /// Un nombre de conexión recibido, para repetirlo en un mensaje: solo
    /// letras, cifras, `-`, `_` y `.`, y como mucho [`MAX_NOMBRE_CONEXION`]
    /// caracteres (lo demás se cambia por `?`; si es más largo, se corta con
    /// `…`).
    pub(super) fn nombre_para_mostrar(n: &str) -> String {
        let mut v: String = n
            .chars()
            .take(MAX_NOMBRE_CONEXION)
            .map(|c| {
                if c.is_ascii_alphanumeric() || "-_.".contains(c) {
                    c
                } else {
                    '?'
                }
            })
            .collect();
        if n.chars().count() > MAX_NOMBRE_CONEXION {
            v.push('…');
        }
        v
    }

    pub(super) async fn redetectar() -> Result<ResumenRed, ServerFnError> {
        let (state, _reserva) = preparar_red().await?;
        let red = instancia::detectar_y_guardar(&state).await.map_err(|e| {
            fallo(
                StatusCode::BAD_GATEWAY,
                t!("instalar-error-router", error = e.texto()),
            )
        })?;
        Ok(ResumenRed::from(&red))
    }

    pub(super) async fn guardar_instancia(
        mut c: CamposInstancia,
    ) -> Result<CamposInstancia, ServerFnError> {
        let (state, _) = preparar().await?;
        if let Some(z) = &c.zona_horaria {
            let z = normalizar_zona(z)
                .ok_or_else(|| fallo(StatusCode::BAD_REQUEST, t!("panel-error-zona")))?;
            c.zona_horaria = Some(z);
        }
        // Solo lo que llegó: lo que no, queda como estaba.
        let mut valores: Vec<(&str, Value)> = Vec::new();
        if let Some(i) = c.idioma {
            let valor = match i.fijo() {
                Some(i) => serde_json::to_value(i).map_err(interno)?,
                None => Value::Null,
            };
            valores.push((claves::IDIOMA, valor));
        }
        if let Some(z) = &c.zona_horaria {
            valores.push((claves::ZONA_HORARIA, Value::String(z.clone())));
        }
        instancia::escribir_varios(&state.db, &valores)
            .await
            .map_err(interno)?;
        if let Some(i) = c.idioma {
            state.fijar_idioma_por_defecto(i.fijo());
        }
        if let Some(z) = &c.zona_horaria {
            state.fijar_zona(Zona::desde_texto(z).unwrap_or_default());
        }
        tracing::info!("parámetros de la instancia guardados");
        Ok(c)
    }

    pub(super) async fn confirmar_firmware() -> Result<(), ServerFnError> {
        let (state, _) = preparar_delicada().await?;
        // La versión que tiene ahora el router: solo esa queda confirmada.
        let hgu::models::Summary {
            model: modelo,
            firmware,
            ..
        } = hgu::read::summary(&state.hgu).await.map_err(|e| {
            fallo(
                StatusCode::BAD_GATEWAY,
                t!(
                    "instalar-error-router",
                    error = crate::changes::Motivo::de_router(&e).texto()
                ),
            )
        })?;
        // Confirmar vale para otro firmware del mismo modelo, no para otro
        // modelo: sus escrituras no se han comprobado.
        if !instancia::modelo_probado(&modelo) {
            return Err(fallo(
                StatusCode::CONFLICT,
                t!("router-modelo-sin-probar", modelo = modelo),
            ));
        }
        if firmware.is_empty() {
            return Err(fallo(
                StatusCode::BAD_GATEWAY,
                t!("instalar-error-router", error = "SWVersion"),
            ));
        }
        instancia::escribir_varios(
            &state.db,
            &[
                (
                    claves::FIRMWARE_CONFIRMADO,
                    serde_json::json!([modelo, firmware]),
                ),
                (claves::MODELO, Value::String(modelo.clone())),
                (claves::SOLO_LECTURA, Value::Bool(false)),
            ],
        )
        .await
        .map_err(interno)?;
        state.catalogo.fijar_modelo(&modelo);
        tracing::info!("firmware del router {firmware} confirmado: fuera el modo solo lectura");
        Ok(())
    }

    fn error_usuario(e: UserError) -> ServerFnError {
        match e {
            UserError::InvalidUsername => {
                fallo(StatusCode::BAD_REQUEST, t!("instalar-error-usuario"))
            }
            UserError::PasswordTooShort => fallo(
                StatusCode::BAD_REQUEST,
                t!(
                    "instalar-error-contrasena-corta",
                    n = auth::MIN_PASSWORD_CHARS
                ),
            ),
            UserError::PasswordTooLong => fallo(
                StatusCode::BAD_REQUEST,
                t!(
                    "instalar-error-contrasena-larga",
                    n = auth::MAX_PASSWORD_BYTES
                ),
            ),
            UserError::Exists => fallo(StatusCode::CONFLICT, t!("panel-error-usuario-existe")),
            UserError::NotFound => {
                fallo(StatusCode::NOT_FOUND, t!("panel-error-usuario-no-existe"))
            }
            UserError::LastUser => fallo(StatusCode::BAD_REQUEST, t!("panel-error-ultimo-usuario")),
            UserError::OwnUser => fallo(StatusCode::BAD_REQUEST, t!("panel-error-usuario-propio")),
            e @ UserError::Db(_) => interno(e),
        }
    }

    pub(super) async fn crear_usuario(
        usuario: String,
        contrasena: String,
    ) -> Result<(), ServerFnError> {
        let (state, _) = preparar_delicada().await?;
        auth::create_user(&state.db, &usuario, &contrasena)
            .await
            .map_err(error_usuario)?;
        tracing::info!("usuario del panel creado: {usuario}");
        Ok(())
    }

    pub(super) async fn borrar_usuario(usuario: String) -> Result<(), ServerFnError> {
        let (state, yo) = preparar_delicada().await?;
        auth::delete_user(&state.db, &usuario, yo.id)
            .await
            .map_err(error_usuario)?;
        tracing::info!("usuario del panel borrado: {usuario} (por {})", yo.username);
        Ok(())
    }

    pub(super) async fn cambiar_contrasena(
        usuario: String,
        contrasena: String,
    ) -> Result<(), ServerFnError> {
        let (state, yo) = preparar_delicada().await?;
        if usuario == yo.username {
            // Ya autenticado: sesión nueva sin pasar por el freno del login
            // (un usuario frenado por otros no se queda fuera).
            let id = auth::change_own_password(&state.db, &yo, &contrasena)
                .await
                .map_err(error_usuario)?;
            auth::poner_cookie_de_sesion(&id);
        } else {
            auth::set_password(&state.db, &usuario, &contrasena)
                .await
                .map_err(error_usuario)?;
        }
        tracing::info!(
            "contraseña del usuario del panel {usuario} cambiada; sus sesiones, cerradas"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "ssr")]
    #[test]
    fn nombre_de_conexion_acotado_en_los_errores() {
        use super::servidor::nombre_para_mostrar;
        assert_eq!(nombre_para_mostrar("ip9"), "ip9");
        assert_eq!(nombre_para_mostrar("<b>x</b>"), "?b?x??b?");
        let largo = "a".repeat(500);
        let v = nombre_para_mostrar(&largo);
        assert_eq!(v.chars().count(), MAX_NOMBRE_CONEXION + 1);
        assert!(v.ends_with('…'));
    }

    #[test]
    fn macs_normalizadas() {
        for m in [
            "AA:BB:CC:00:11:22",
            "aa-bb-cc-00-11-22",
            "aabb.cc00.1122",
            "AABBCC001122",
        ] {
            assert_eq!(
                normalizar_mac(m).as_deref(),
                Some("aa:bb:cc:00:11:22"),
                "{m}"
            );
        }
        for m in [
            "",
            "aa:bb:cc:00:11",
            "aa:bb:cc:00:11:2g",
            "aa:bb:cc:00:11:22:33",
        ] {
            assert_eq!(normalizar_mac(m), None, "{m}");
        }
    }

    #[test]
    fn zonas_horarias() {
        for (z, n) in [
            ("Europe/Madrid", "Europe/Madrid"),
            ("Atlantic/Canary", "Atlantic/Canary"),
            (" UTC ", "UTC"),
            ("UTC+00:00", "UTC"),
            ("UTC+01:00", "UTC+01:00"),
            ("UTC-12:30", "UTC-12:30"),
            ("", ZONA_POR_DEFECTO),
        ] {
            assert_eq!(normalizar_zona(z).as_deref(), Some(n), "{z}");
        }
        for z in ["utc", "America/New_York", "UTC+1", "UTC+14:30", "UTC 01:00"] {
            assert_eq!(normalizar_zona(z), None, "{z}");
        }
        let fijos = desfases_fijos();
        assert!(
            fijos
                .iter()
                .all(|z| matches!(Zona::desde_texto(z), Some(Zona::Fija(d)) if d != 0)),
            "{fijos:?}"
        );
        assert!(fijos.contains(&"UTC+01:00".to_owned()));
        assert!(fijos.contains(&"UTC-03:30".to_owned()));
    }
}
