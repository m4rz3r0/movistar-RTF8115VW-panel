//! Lo que el panel sabe de cada dispositivo de la casa y el router no: el
//! nombre y el dibujo que le pone el usuario, desde cuándo se conoce y la
//! última vez que se vio. Va por MAC.
//!
//! La tabla `dispositivos` no es una migración: sqlx no arranca con una base
//! que lleve migraciones que el programa no conoce, y desde el panel de
//! versiones se puede volver a una anterior. Con `IF NOT EXISTS`, las
//! versiones de antes la ignoran y las nuevas la encuentran como estaba.

use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use serde::{Deserialize, Serialize};

/// Lo más largo de un nombre puesto a mano, en caracteres.
pub const MAX_NOMBRE: usize = 40;

/// Qué es un dispositivo: elige su dibujo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tipo {
    #[default]
    Otro,
    Movil,
    Tableta,
    Portatil,
    Ordenador,
    Tele,
    Consola,
    Camara,
    Altavoz,
    Domotica,
    Impresora,
    Servidor,
}

impl Tipo {
    pub const TODOS: [Tipo; 12] = [
        Tipo::Movil,
        Tipo::Tableta,
        Tipo::Portatil,
        Tipo::Ordenador,
        Tipo::Tele,
        Tipo::Consola,
        Tipo::Camara,
        Tipo::Altavoz,
        Tipo::Domotica,
        Tipo::Impresora,
        Tipo::Servidor,
        Tipo::Otro,
    ];

    /// Cómo se guarda (y el final de su clave de traducción).
    pub fn codigo(self) -> &'static str {
        match self {
            Tipo::Otro => "otro",
            Tipo::Movil => "movil",
            Tipo::Tableta => "tableta",
            Tipo::Portatil => "portatil",
            Tipo::Ordenador => "ordenador",
            Tipo::Tele => "tele",
            Tipo::Consola => "consola",
            Tipo::Camara => "camara",
            Tipo::Altavoz => "altavoz",
            Tipo::Domotica => "domotica",
            Tipo::Impresora => "impresora",
            Tipo::Servidor => "servidor",
        }
    }

    pub fn desde_codigo(c: &str) -> Option<Tipo> {
        Tipo::TODOS.into_iter().find(|t| t.codigo() == c)
    }

    /// El que sugiere el nombre que da el propio dispositivo.
    pub fn adivinar(nombre: &str) -> Tipo {
        const PISTAS: [(Tipo, &[&str]); 11] = [
            (Tipo::Tableta, &["ipad", "tablet", "tab-", "kindle"]),
            (
                Tipo::Movil,
                &[
                    "iphone", "galaxy", "android", "pixel", "redmi", "xiaomi", "poco", "oneplus",
                    "oppo", "realme", "phone", "movil", "huawei", "honor",
                ],
            ),
            (
                Tipo::Consola,
                &[
                    "switch",
                    "nintendo",
                    "playstation",
                    "ps4",
                    "ps5",
                    "xbox",
                    "deck",
                    "wii",
                ],
            ),
            (
                Tipo::Tele,
                &[
                    "tv",
                    "webos",
                    "bravia",
                    "chromecast",
                    "roku",
                    "deco",
                    "firestick",
                ],
            ),
            (
                Tipo::Portatil,
                &["portatil", "laptop", "macbook", "thinkpad", "notebook"],
            ),
            (Tipo::Camara, &["cam", "ipc", "nvr"]),
            (
                Tipo::Altavoz,
                &["echo", "alexa", "sonos", "homepod", "google-home", "nest"],
            ),
            (
                Tipo::Impresora,
                &["print", "impresora", "epson", "canon", "brother", "hp-"],
            ),
            (
                Tipo::Domotica,
                &[
                    "esp_",
                    "esp-",
                    "espressif",
                    "tasmota",
                    "shelly",
                    "tuya",
                    "sonoff",
                    "bulb",
                    "wiz",
                    "tapo",
                    "plug",
                    "enchufe",
                    "hue",
                    "luz",
                ],
            ),
            (
                Tipo::Servidor,
                &[
                    "server",
                    "servidor",
                    "nas",
                    "freebsd",
                    "raspberry",
                    "synology",
                ],
            ),
            (
                Tipo::Ordenador,
                &["pc", "desktop", "imac", "sobremesa", "mac-"],
            ),
        ];
        let n = nombre.to_lowercase();
        PISTAS
            .iter()
            .find(|(_, p)| p.iter().any(|p| n.contains(p)))
            .map_or(Tipo::Otro, |(t, _)| *t)
    }
}

/// Le pone nombre y dibujo al dispositivo `mac`. Sin nombre, vuelve al que
/// da el propio dispositivo.
#[server(endpoint = "save_device", input = Json)]
pub async fn guardar_dispositivo(
    mac: String,
    nombre: String,
    tipo: Tipo,
) -> Result<(), ServerFnError> {
    use crate::servidor::{app_state, fallo, interno};
    crate::auth::require_user().await?;
    let mac = crate::panel_ajustes::normalizar_mac(&mac).ok_or_else(|| {
        fallo(
            axum::http::StatusCode::BAD_REQUEST,
            crate::t!("casa-equipo-error"),
        )
    })?;
    let nombre: String = nombre
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NOMBRE)
        .collect();
    servidor::guardar(&app_state()?.db, &mac, &nombre, tipo)
        .await
        .map_err(interno)
}

#[cfg(feature = "ssr")]
pub mod servidor {
    use super::*;
    use crate::ui::estado::EstadoVista;
    use hgu::models::LanHost;
    use sqlx::{Row, SqlitePool};
    use std::collections::HashMap;

    /// Cuánto se dice que un dispositivo es nuevo.
    const NUEVO_S: i64 = 3 * 24 * 3600;

    /// Lo que se sabe de un dispositivo.
    #[derive(Clone, Debug, Default)]
    pub struct Ficha {
        pub nombre: Option<String>,
        pub tipo: Option<Tipo>,
        /// Cuándo se vio por primera vez; 0 si ya estaba al empezar a apuntar.
        pub desde: i64,
        pub visto: i64,
    }

    pub type Fichas = HashMap<String, Ficha>;

    /// Crea la tabla si no está (ver el módulo).
    pub async fn crear_tabla(db: &SqlitePool) -> Result<(), sqlx::Error> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS dispositivos (
                mac    TEXT PRIMARY KEY,
                nombre TEXT,
                tipo   TEXT,
                desde  INTEGER NOT NULL,
                visto  INTEGER NOT NULL
            ) STRICT",
        )
        .execute(db)
        .await
        .map(drop)
    }

    /// Todas las fichas, por MAC en minúsculas.
    pub async fn leer(db: &SqlitePool) -> Result<Fichas, sqlx::Error> {
        let filas = sqlx::query("SELECT mac, nombre, tipo, desde, visto FROM dispositivos")
            .fetch_all(db)
            .await?;
        filas
            .into_iter()
            .map(|f| {
                let tipo: Option<String> = f.try_get("tipo")?;
                Ok((
                    f.try_get("mac")?,
                    Ficha {
                        nombre: f.try_get("nombre")?,
                        tipo: tipo.as_deref().and_then(Tipo::desde_codigo),
                        desde: f.try_get("desde")?,
                        visto: f.try_get("visto")?,
                    },
                ))
            })
            .collect()
    }

    /// Las fichas para pintar: si no se pueden leer, ninguna (los nombres del
    /// router valen igual) y queda en el registro.
    pub async fn para_pintar(db: &SqlitePool) -> Fichas {
        leer(db)
            .await
            .inspect_err(|e| tracing::error!("no se pueden leer los dispositivos: {e}"))
            .unwrap_or_default()
    }

    /// Apunta que los `hosts` conectados se han visto `ahora`. La primera
    /// vez, con la tabla vacía, todos son ya conocidos: no hay nada nuevo.
    pub async fn apuntar(
        db: &SqlitePool,
        hosts: &[LanHost],
        ahora: i64,
    ) -> Result<(), sqlx::Error> {
        let mut tx = db.begin().await?;
        let hay: i64 = sqlx::query("SELECT EXISTS (SELECT 1 FROM dispositivos)")
            .fetch_one(&mut *tx)
            .await?
            .try_get(0)?;
        let desde = if hay == 0 { 0 } else { ahora };
        for h in hosts.iter().filter(|h| h.active && !h.mac.is_empty()) {
            sqlx::query(
                "INSERT INTO dispositivos (mac, desde, visto) VALUES (?1, ?2, ?3)
                 ON CONFLICT (mac) DO UPDATE SET visto = ?3",
            )
            .bind(h.mac.to_lowercase())
            .bind(desde)
            .bind(ahora)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await
    }

    /// Guarda el nombre y el tipo de `mac` (en minúsculas). Lo que se nombra
    /// deja de ser nuevo.
    pub async fn guardar(
        db: &SqlitePool,
        mac: &str,
        nombre: &str,
        tipo: Tipo,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO dispositivos (mac, nombre, tipo, desde, visto) VALUES (?1, ?2, ?3, 0, 0)
             ON CONFLICT (mac) DO UPDATE SET nombre = ?2, tipo = ?3, desde = 0",
        )
        .bind(mac)
        .bind((!nombre.is_empty()).then_some(nombre))
        .bind(tipo.codigo())
        .execute(db)
        .await
        .map(drop)
    }

    /// Pone en `v` los nombres, los tipos y las fechas de las fichas.
    pub fn poner(v: &mut EstadoVista, fichas: &Fichas) {
        for h in &mut v.hosts {
            let f = fichas.get(&h.mac.to_lowercase());
            h.tipo = f
                .and_then(|f| f.tipo)
                .unwrap_or_else(|| Tipo::adivinar(&h.nombre));
            let Some(f) = f else { continue };
            if let Some(n) = &f.nombre {
                h.del_router = std::mem::replace(&mut h.nombre, n.clone());
                h.puesto = true;
            }
            h.visto = (f.visto > 0).then_some(f.visto);
            h.nuevo = f.desde > 0 && v.ahora - f.desde < NUEVO_S;
        }
    }

    /// Pone los nombres de las fichas en la lista de dispositivos tal como la
    /// da el router (`cbGetLanHostList`): todo lo que la lee los usa.
    pub fn poner_en_lista(n: &mut hgu::xml::XmlNode, fichas: &Fichas) {
        for h in n.children.iter_mut().filter(|c| c.tag == "rtm_cfg_host") {
            let Some(nombre) = h
                .text_of("mac_addr")
                .and_then(|m| fichas.get(&m.to_lowercase()))
                .and_then(|f| f.nombre.clone())
            else {
                continue;
            };
            if let Some(c) = h.children.iter_mut().find(|c| c.tag == "hostname") {
                c.text = nombre;
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn host(mac: &str) -> LanHost {
            LanHost {
                ip: "192.168.1.60".into(),
                mac: mac.into(),
                hostname: String::new(),
                iface: String::new(),
                active: true,
            }
        }

        /// Lo que había al empezar no es nuevo, lo que llega después sí, y
        /// el nombre puesto a mano sobrevive a que se vuelva a ver.
        #[tokio::test]
        async fn nuevo_solo_lo_que_llega_despues() {
            let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
            crear_tabla(&db).await.unwrap();
            crear_tabla(&db).await.unwrap();
            apuntar(&db, &[host("02:00:00:00:00:0A")], 100)
                .await
                .unwrap();
            apuntar(
                &db,
                &[host("02:00:00:00:00:0A"), host("02:00:00:00:00:0b")],
                200,
            )
            .await
            .unwrap();
            let f = leer(&db).await.unwrap();
            assert_eq!(f["02:00:00:00:00:0a"].desde, 0);
            assert_eq!(f["02:00:00:00:00:0b"].desde, 200);
            guardar(&db, "02:00:00:00:00:0b", "Tele", Tipo::Tele)
                .await
                .unwrap();
            apuntar(&db, &[host("02:00:00:00:00:0b")], 300)
                .await
                .unwrap();
            let f = &leer(&db).await.unwrap()["02:00:00:00:00:0b"];
            assert_eq!(f.nombre.as_deref(), Some("Tele"));
            assert_eq!((f.desde, f.visto), (0, 300));
        }
    }
}
