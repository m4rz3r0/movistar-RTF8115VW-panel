//! Cambiar la contraseña del router (la de su web, con la que también entra
//! el panel) desde «Configuración del router → Conexión con el router».
//!
//! No pasa por el gestor de cambios: su vigilancia entra en el router con
//! las credenciales guardadas, y justo esas son las que cambian. El flujo
//! propio ([`cambiar_contrasena_router`]) aparta el gestor, para el sondeo,
//! escribe la nueva y prueba a entrar con ella antes de quedársela. Si no
//! entra, comprueba si sigue valiendo la anterior: si vale, el router puede
//! estar aplicándola con retraso, y se reintenta con la nueva pocas veces,
//! con espera creciente, hasta el plazo
//! [`plazo_rechazada`](crate::state::AppState::plazo_rechazada); si no
//! vale ninguna, vuelve a poner la anterior por la sesión que sigue
//! abierta.
//! Los valores viajan en XOR, como en la web oficial
//! ([`hgu::fmt::codificar_cambio_contrasena`]). Cada intento acaba en el
//! Historial (`seguridad.contrasena_router`) sin ningún valor y sin
//! «Deshacer».
//!
//! Exige reautenticación. Las contraseñas no salen nunca en el registro, en
//! los errores ni en el Historial; las respuestas van con `no-store`.
//!
//! Como todo lo que escribe, solo si está comprobada en el modelo del
//! router (`cbModifyPwd` en el catálogo). Hoy no lo está en ninguno: la
//! tarjeta lo dice y el servidor no la envía.

use leptos::prelude::*;
use leptos::server_fn::codec::Json;

pub use crate::contrasena_forma::{
    ErrorNueva, MAX_BYTES, MIN_BYTES, texto_error_nueva, validar_forma, validar_forma_hasta,
    validar_nueva,
};

/// Comprueba, antes de pedir la confirmación, que se puede cambiar a
/// `nueva`: reautenticación y la contraseña válida (también distinta de la
/// actual). No escribe nada.
#[server(endpoint = "check_router_password", input = Json)]
pub async fn comprobar_contrasena_router(nueva: String) -> Result<(), ServerFnError> {
    servidor::comprobar(nueva).await
}

/// Cambia la contraseña del router a `nueva` y el panel pasa a usarla, si
/// entra con ella (ver el módulo). Exige reautenticación; 409 con otro
/// cambio en curso.
#[server(endpoint = "change_router_password", input = Json)]
pub async fn cambiar_contrasena_router(nueva: String) -> Result<(), ServerFnError> {
    servidor::cambiar(nueva).await
}

#[cfg(feature = "ssr")]
mod reintentos;

#[cfg(feature = "ssr")]
pub(crate) mod servidor {
    use super::*;
    use crate::changes::Nota;
    use crate::{
        instalar::servidor::{fallo, interno, probar},
        instancia::{self, CredencialesRouter},
        panel_ajustes::servidor::preparar_delicada,
        state::AppState,
    };
    use ::i18n::Idioma;
    use axum::http::StatusCode;
    use hgu::client::Exclusiva;
    use std::time::Duration;

    /// Lo más que se espera a que se pare el sondeo (acaba su ciclo).
    const ESPERA_SONDEO: Duration = Duration::from_secs(30);
    /// Título del cambio en el Historial: el del ajuste.
    const TITULO: &str = "ajuste-seguridad-contrasena_router-titulo";

    /// Cómo acaba un intento que no cambia la contraseña.
    #[derive(Debug, PartialEq, Eq)]
    pub(crate) enum Fallo {
        /// Hay un cambio aplicándose o vigilándose.
        EnCurso,
        /// El panel aún no tiene el router configurado.
        SinRouter,
        /// Panel en solo lectura (firmware sin probar ni confirmar).
        SoloLectura,
        /// Sin comprobar en este modelo de router.
        SinComprobar,
        Nueva(ErrorNueva),
        /// El sondeo no se paró a tiempo: no se ha escrito nada.
        Sondeo,
        /// El router sigue con la anterior: no aceptó la nueva.
        Rechazada,
        /// No se pudo entrar con la nueva; se ha vuelto a poner la anterior.
        Restaurada,
        /// No se entra ni con la nueva ni con la anterior.
        Grave,
        /// El router entró con la nueva, pero el panel no pudo guardarla;
        /// `restaurada`: se volvió a poner la anterior.
        NoGuardada {
            restaurada: bool,
        },
        /// Error del propio panel (sin contraseñas en el texto).
        Interno(String),
    }

    /// Un [`Fallo`] como clave de traducción con sus argumentos: para la
    /// respuesta (en el idioma de la página) y para el Historial, que lo
    /// pinta en el idioma de quien lo mira. Las claves quedan guardadas en
    /// la base de datos: no se renombran ni se borran.
    fn nota(f: &Fallo) -> Nota {
        match f {
            Fallo::EnCurso => Nota::clave("contrasena-router-error-en-curso"),
            Fallo::SinRouter => Nota::clave("contrasena-router-error-sin-router"),
            Fallo::SoloLectura => Nota::clave("panel-solo-lectura"),
            Fallo::SinComprobar => Nota::clave("contrasena-router-error-sin-comprobar"),
            Fallo::Nueva(e) => Nota::de_contrasena(*e, MAX_BYTES),
            Fallo::Sondeo => Nota::clave("contrasena-router-error-sondeo"),
            Fallo::Rechazada => Nota::clave("contrasena-router-error-rechazada"),
            Fallo::Restaurada => Nota::clave("contrasena-router-error-restaurada"),
            Fallo::Grave => Nota::clave("contrasena-router-error-grave"),
            Fallo::NoGuardada { restaurada: true } => {
                Nota::clave("contrasena-router-error-no-guardada")
            }
            Fallo::NoGuardada { restaurada: false } => Nota::clave("contrasena-router-error-grave"),
            Fallo::Interno(_) => Nota::clave("comun-error-interno"),
        }
    }

    /// Texto de un [`Fallo`] que llegó a hablar con el router, en `idioma`.
    fn texto(f: &Fallo, idioma: Idioma) -> String {
        nota(f).en(idioma)
    }

    /// Error de la server function para `f` (con su código HTTP).
    fn a_error(f: Fallo, idioma: Idioma) -> ServerFnError {
        let status = match &f {
            Fallo::EnCurso | Fallo::SinComprobar => StatusCode::CONFLICT,
            Fallo::SinRouter | Fallo::Nueva(_) => StatusCode::BAD_REQUEST,
            Fallo::SoloLectura => StatusCode::FORBIDDEN,
            Fallo::Sondeo => StatusCode::SERVICE_UNAVAILABLE,
            Fallo::Rechazada | Fallo::Restaurada | Fallo::Grave => StatusCode::BAD_GATEWAY,
            Fallo::NoGuardada { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            Fallo::Interno(m) => return interno(m),
        };
        fallo(status, texto(&f, idioma))
    }

    /// ¿Está comprobado el cambio en el modelo de este router?
    pub(crate) fn comprobada(state: &AppState) -> bool {
        let c = &state.catalogo;
        c.funcion(hgu::fmt::CAMBIO_CONTRASENA)
            .is_some_and(|f| c.escribible(f))
    }

    async fn permitido(state: &AppState) -> Result<(), Fallo> {
        if instancia::solo_lectura(&state.db).await {
            Err(Fallo::SoloLectura)
        } else if !comprobada(state) {
            Err(Fallo::SinComprobar)
        } else {
            Ok(())
        }
    }

    pub(super) async fn comprobar(nueva: String) -> Result<(), ServerFnError> {
        let (state, _) = preparar_delicada().await?;
        let idioma = crate::ui::i18n::idioma_actual();
        let c = instancia::leer_credenciales(&state.db, &state.history_key)
            .await
            .map_err(interno)?
            .ok_or_else(|| a_error(Fallo::SinRouter, idioma))?;
        permitido(&state).await.map_err(|f| a_error(f, idioma))?;
        validar_nueva(&nueva, &c.contrasena).map_err(|e| a_error(Fallo::Nueva(e), idioma))
    }

    pub(super) async fn cambiar(nueva: String) -> Result<(), ServerFnError> {
        let (state, yo) = preparar_delicada().await?;
        let idioma = crate::ui::i18n::idioma_actual();
        // En su propia tarea: si quien lo pidió se va (cierra la página), el
        // cambio sigue hasta el final y no queda a medias entre el router y
        // el panel. Las guardas (el gestor apartado, el sondeo en pausa) se
        // sueltan al acabar, también con un pánico.
        let tarea =
            tokio::spawn(async move { cambiar_y_anotar(&state, &yo.username, &nueva).await });
        match tarea.await {
            Ok(r) => r.map_err(|f| a_error(f, idioma)),
            Err(e) => Err(interno(format!(
                "el cambio de la contraseña del router se interrumpió: {e}"
            ))),
        }
    }

    /// El flujo completo de [`cambiar_contrasena_router`] para el usuario
    /// del panel `usuario` (para el Historial).
    async fn cambiar_y_anotar(state: &AppState, usuario: &str, nueva: &str) -> Result<(), Fallo> {
        // Mientras viva, el gestor no empieza ningún cambio; al soltarse,
        // invalida la caché de lecturas.
        let _reserva = state
            .cambios()
            .map(|m| m.excluir_cambios())
            .transpose()
            .map_err(|_| Fallo::EnCurso)?;
        let actual = instancia::leer_credenciales(&state.db, &state.history_key)
            .await
            .map_err(Fallo::Interno)?
            .ok_or(Fallo::SinRouter)?;
        permitido(state).await?;
        validar_nueva(nueva, &actual.contrasena).map_err(Fallo::Nueva)?;
        // Sin sondeo hasta el final: que nadie entre en el router con la
        // contraseña de antes mientras cambia.
        let _pausa = tokio::time::timeout(ESPERA_SONDEO, state.poller.pause())
            .await
            .map_err(|_| Fallo::Sondeo)?;
        let r = en_el_router(state, &actual, nueva).await;
        let resultado = match &r {
            // La clave, no el texto: el Historial la pinta en el idioma de
            // quien lo mira.
            Ok(()) => Ok(Nota::clave("contrasena-router-historial-nota")),
            Err(f) => Err(nota(f)),
        };
        anotar(
            state,
            usuario,
            hgu::fmt::CAMBIO_CONTRASENA,
            TITULO,
            resultado,
        )
        .await;
        // Lo leído para mostrar pudo ser con la sesión de antes.
        state.lecturas.invalidar();
        r
    }

    /// Escribe el cambio de `de` a `a` por la sesión del panel (`sesion`, con
    /// su cerrojo tomado). Es la única escritura del panel que no pasa por el
    /// gestor de cambios ni por el bloqueo del catálogo (`bloqueada`): el
    /// gestor no podría vigilarla ni revertirla, porque cambia las
    /// credenciales con las que entra. La Biblioteca la sigue teniendo
    /// bloqueada. El resultado solo se anota: lo que vale es si después se
    /// entra.
    async fn escribir(sesion: &mut Exclusiva<'_>, usuario: &str, de: &str, a: &str) {
        let params = hgu::fmt::parametros_cambio_contrasena(usuario, de, a);
        let params: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let r = sesion
            .write(
                hgu::fmt::PAGINA_CAMBIO_CONTRASENA,
                hgu::fmt::CAMBIO_CONTRASENA,
                &params,
            )
            .await;
        match r {
            Ok(_) => {}
            // El texto del router no se anota: no se sabe qué repite.
            Err(hgu::Error::CallFailed { result, .. }) => {
                tracing::warn!("el router rechazó el cambio de su contraseña (Result={result})")
            }
            Err(e @ (hgu::Error::Network(_) | hgu::Error::NoConfigurado)) => {
                tracing::warn!("cambio de la contraseña del router sin respuesta: {e}")
            }
            Err(_) => tracing::warn!("cambio de la contraseña del router sin respuesta válida"),
        }
    }

    /// ¿Entra el panel en el router con `c`? (Un cliente y una sesión
    /// aparte, que se cierra: no espera al cerrojo de `state.hgu`.)
    /// Si tarda más de [`AppState::espera_prueba_router`], no entra.
    async fn entra(state: &AppState, c: &CredencialesRouter) -> bool {
        let prueba = probar(state, &c.url, &c.usuario, &c.contrasena);
        match tokio::time::timeout(state.espera_prueba_router, prueba).await {
            Ok(r) => r.is_ok(),
            Err(_) => {
                tracing::warn!("la prueba de acceso al router no respondió a tiempo");
                false
            }
        }
    }

    /// Vuelve a poner `actual.contrasena` en el router (que tendría `nueva`)
    /// por la sesión del panel, que sigue abierta, y dice si se entra con
    /// ella.
    async fn restaurar(
        state: &AppState,
        sesion: &mut Exclusiva<'_>,
        actual: &CredencialesRouter,
        nueva: &str,
    ) -> bool {
        escribir(sesion, &actual.usuario, nueva, &actual.contrasena).await;
        entra(state, actual).await
    }

    async fn en_el_router(
        state: &AppState,
        actual: &CredencialesRouter,
        nueva: &str,
    ) -> Result<(), Fallo> {
        // El cerrojo del cliente del panel, sin ceder, durante todo el
        // cambio: ninguna otra llamada por él (una página de Ajustes, la
        // Biblioteca) puede cerrar ni renovar la sesión de la que depende la
        // vuelta atrás. Las pruebas de acceso usan su propio cliente, así que
        // no esperan por él. Se suelta antes de `reconfigurar`, que lo toma.
        let mut sesion = state.hgu.en_exclusiva().await;
        escribir(&mut sesion, &actual.usuario, &actual.contrasena, nueva).await;
        let c = CredencialesRouter {
            contrasena: nueva.to_owned(),
            ..actual.clone()
        };
        if !entra(state, &c).await {
            if !entra(state, actual).await {
                return restaurar_o_grave(state, &mut sesion, actual, nueva).await;
            }
            if !aplicada_tarde(state, &c).await {
                // Agotado el plazo, se confirma que la anterior sigue
                // entrando: el router pudo aplicar la nueva justo después
                // del último reintento.
                if entra(state, actual).await {
                    tracing::warn!(
                        "el router no aceptó la contraseña nueva: sigue con la anterior y el \
                         panel también"
                    );
                    return Err(Fallo::Rechazada);
                }
                if !entra(state, &c).await {
                    return restaurar_o_grave(state, &mut sesion, actual, nueva).await;
                }
            }
            tracing::info!("el router ha aplicado la contraseña nueva con retraso");
        }
        if let Err(e) = instancia::guardar_credenciales(&state.db, &state.history_key, &c).await {
            // El router ya tiene la nueva, pero el panel seguiría con la
            // anterior: se vuelve a poner la anterior.
            tracing::error!("contraseña del router cambiada pero sin guardar: {e}");
            let restaurada = restaurar(state, &mut sesion, actual, nueva).await;
            return Err(Fallo::NoGuardada { restaurada });
        }
        drop(sesion);
        state.hgu.reconfigurar(c.client_config(&state.cfg)).await;
        state.poller.despertar();
        tracing::info!("contraseña del router cambiada: el panel ya entra con la nueva");
        Ok(())
    }

    /// El router respondió al cambio, la nueva no entra y la anterior sí:
    /// puede que aún la esté aplicando. Se reintenta entrar con `nueva` unas
    /// pocas veces con espera creciente dentro de
    /// [`AppState::plazo_rechazada`] ([`super::reintentos::pausas`]: cada
    /// intento fallido acerca el bloqueo por intentos del router); dice si
    /// llegó a entrar. Si no, `en_el_router` aún comprueba la anterior.
    async fn aplicada_tarde(state: &AppState, nueva: &CredencialesRouter) -> bool {
        for pausa in super::reintentos::pausas(state.plazo_rechazada) {
            tokio::time::sleep(pausa).await;
            if entra(state, nueva).await {
                return true;
            }
        }
        false
    }

    /// No se entra ni con la nueva ni con la anterior: se vuelve a poner la
    /// anterior y, si tampoco entra con ella, es grave.
    async fn restaurar_o_grave(
        state: &AppState,
        sesion: &mut Exclusiva<'_>,
        actual: &CredencialesRouter,
        nueva: &str,
    ) -> Result<(), Fallo> {
        if restaurar(state, sesion, actual, nueva).await {
            tracing::warn!(
                "el panel no pudo entrar con la contraseña nueva del router: se ha vuelto a poner \
                 la anterior"
            );
            Err(Fallo::Restaurada)
        } else {
            tracing::error!(
                "el panel no entra en el router ni con la contraseña nueva ni con la anterior; \
                 sigue con la anterior guardada"
            );
            Err(Fallo::Grave)
        }
    }

    /// Riesgo del cambio en el Historial: el de la función en el catálogo.
    fn riesgo(state: &AppState, funcion: &str) -> &'static str {
        match state.catalogo.funcion(funcion).map(|f| f.riesgo) {
            Some(catalogo::Riesgo::Bajo) => "bajo",
            Some(catalogo::Riesgo::Alto) => "alto",
            _ => "medio",
        }
    }

    /// Apunta en el Historial un intento de `funcion` (un cambio que no pasa
    /// por el gestor), con el título `titulo`: aplicado con su nota o
    /// fallido con el motivo, sin ningún valor y sin nada que deshacer (sin
    /// pasos).
    async fn anotar(
        state: &AppState,
        usuario: &str,
        funcion: &str,
        titulo: &str,
        r: Result<Nota, Nota>,
    ) {
        let (estado, error, nota) = match r {
            Ok(n) => ("aplicado", None, Some(n.guardar())),
            Err(n) => ("fallido", Some(n.guardar()), None),
        };
        let ahora = crate::series::now();
        let fila = sqlx::query(
            "INSERT INTO changes (ts, updated, user_id, usuario, funcion, riesgo, estado, \
             operacion, diff, anteriores, error, nota, titulo) VALUES (?, ?, \
             (SELECT id FROM users WHERE username = ?), ?, ?, ?, ?, 'accion', '[]', '{}', ?, ?, \
             ?)",
        )
        .bind(ahora)
        .bind(ahora)
        .bind(usuario)
        .bind(usuario)
        .bind(funcion)
        .bind(riesgo(state, funcion))
        .bind(estado)
        .bind(error)
        .bind(nota)
        .bind(titulo)
        .execute(&state.db)
        .await;
        if let Err(e) = fila {
            tracing::error!("no se puede apuntar en el Historial el cambio ({funcion}): {e}");
        }
    }
}
