//! Datos de la página de estado: tipos que viajan al navegador, server
//! functions (`estado_actual`, `series`, `cortes`) y, en el servidor, su
//! construcción a partir de la instantánea del sondeo.
//!
//! Los tipos de aquí no dependen de `hgu` (que solo existe en el servidor) y
//! nunca llevan secretos: de las redes WiFi solo se envía si tienen clave, no
//! la clave.

use crate::dispositivos::Tipo;
use crate::t;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Intervalo de las gráficas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rango {
    /// Última hora.
    #[default]
    Hora,
    /// Últimas 24 h.
    Dia,
    /// Últimos 7 d.
    Semana,
}

impl Rango {
    pub const TODOS: [Rango; 3] = [Rango::Hora, Rango::Dia, Rango::Semana];

    /// Duración en segundos.
    pub fn segundos(self) -> i64 {
        match self {
            Rango::Hora => 3600,
            Rango::Dia => 24 * 3600,
            Rango::Semana => 7 * 24 * 3600,
        }
    }

    /// Texto del selector (unidades, iguales en los dos idiomas).
    pub fn etiqueta(self) -> &'static str {
        match self {
            Rango::Hora => "1 h",
            Rango::Dia => "24 h",
            Rango::Semana => "7 d",
        }
    }

    /// Texto largo («última hora», …).
    pub fn descripcion(self) -> String {
        match self {
            Rango::Hora => t!("estado-rango-hora"),
            Rango::Dia => t!("estado-rango-dia"),
            Rango::Semana => t!("estado-rango-semana"),
        }
    }
}

/// Gravedad de un aviso.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Nivel {
    Info,
    Aviso,
    Error,
}

/// Aviso informativo derivado de los datos.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aviso {
    pub nivel: Nivel,
    pub texto: String,
}

/// Equipo de la LAN.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostVista {
    pub ip: String,
    pub mac: String,
    pub nombre: String,
    pub activo: bool,
    /// Tiene reserva DHCP fija (por MAC).
    pub fijo: bool,
    /// «WiFi 5 GHz · SSID» si está asociado a una red del router; «Cable» si
    /// está activo y no lo está; `None` si está inactivo.
    pub interfaz: Option<String>,
    pub via: Via,
    /// Potencia con la que lo oye el router, por WiFi (dBm).
    pub rssi: Option<i32>,
    pub tipo: Tipo,
    /// El nombre lo ha puesto el usuario; `del_router`, el que da él.
    pub puesto: bool,
    pub del_router: String,
    /// La última vez que se vio, si el panel lo ha apuntado.
    pub visto: Option<i64>,
    /// Apareció hace poco y nadie le ha puesto nombre.
    pub nuevo: bool,
}

/// Por dónde llega un dispositivo a la red.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Via {
    /// No está conectado.
    #[default]
    Ninguna,
    Cable,
    Wifi24,
    Wifi5,
    Invitados,
}

/// Red WiFi (SSID) sin su clave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedWifiVista {
    pub ssid: String,
    /// «2,4 GHz» o «5 GHz».
    pub banda: String,
    /// Canal del radio («auto» o el número).
    pub canal: String,
    /// La red y su radio están activados.
    pub activa: bool,
    /// El radio está apagado (la red no emite aunque esté activada).
    pub radio_apagado: bool,
    /// Autenticación y cifrado legibles.
    pub seguridad: String,
    /// Tiene clave (nunca se envía cuál).
    pub con_clave: bool,
    pub wps: bool,
    /// Estaciones asociadas.
    pub asociados: u32,
}

/// Estado actual del router para la página.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EstadoVista {
    /// Hora del servidor al responder.
    pub ahora: i64,
    /// Hora del último dato correcto; `None` si aún no hay ninguno.
    pub at: Option<i64>,
    /// El sondeo tiene datos recientes y sin error.
    pub router_ok: bool,
    /// El panel aún no tiene las credenciales del router: no hay datos ni
    /// se intenta leerlo.
    pub sin_configurar: bool,
    /// Error del último intento de lectura.
    pub error: Option<String>,
    pub modelo: String,
    pub firmware: String,
    /// Conexión PPP principal (`ip2`) levantada.
    pub internet_up: bool,
    pub ip_publica: Option<String>,
    /// Desde cuándo hay conexión, si el panel vio el último corte cerrarse
    /// después del arranque del router.
    pub conexion_desde: Option<i64>,
    /// Desde cuándo está caída la conexión (corte abierto).
    pub caida_desde: Option<i64>,
    /// Arranque del router (hora del dato menos su tiempo encendido).
    pub encendido_desde: Option<i64>,
    /// Carga media a 1, 5 y 15 min.
    pub load: (f32, f32, f32),
    pub ram_pct: f32,
    pub ram_total_kb: u64,
    /// Equipos LAN activos.
    pub clientes: u32,
    /// De ellos, asociados a la WiFi del router.
    pub clientes_wifi: u32,
    pub hosts: Vec<HostVista>,
    pub wifi: Vec<RedWifiVista>,
    /// Hora de los datos de clientes y WiFi.
    pub lentos_at: Option<i64>,
    /// Bajada y subida de la última muestra, solo si es de la misma lectura
    /// que el resto del estado (a menos de 3 intervalos de `at`).
    pub bajada_bps: Option<f64>,
    pub subida_bps: Option<f64>,
    /// Hasta cuándo valen los datos: `ahora` si el sondeo está sano, `at` si
    /// no (los tiempos de conexión no siguen creciendo sin datos).
    pub medido_hasta: i64,
    pub avisos: Vec<Aviso>,
    /// La fibra, de la última lectura de 60 s; `None` si no se ha leído.
    #[serde(default)]
    pub fibra: Option<FibraVista>,
    /// El panel sabe reiniciar este modelo.
    #[serde(default)]
    pub puede_reiniciar: bool,
    /// El panel sabe fijar la IP de un dispositivo en este modelo.
    #[serde(default)]
    pub puede_fijar: bool,
    /// La dirección de la web del propio router.
    #[serde(default)]
    pub web_router: String,
}

/// La fibra (`hgu::models::Fibra`): estado de la ONT (1…7, O5 es
/// «operativa») y, si el router los da, el modo PON y los datos ópticos.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FibraVista {
    pub estado: Option<u8>,
    pub modo_pon: Option<String>,
    pub rx_dbm: Option<f32>,
    pub tx_dbm: Option<f32>,
    pub temperatura_c: Option<f32>,
}

/// Muestra de las series.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SampleVista {
    pub ts: i64,
    pub rx_bps: Option<f64>,
    pub tx_bps: Option<f64>,
    pub load1: f32,
    pub ram_used_pct: f32,
    pub clients: Option<u32>,
    pub wan_up: bool,
}

/// Corte de la conexión: `hasta = None` si sigue caída.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorteVista {
    pub desde: i64,
    pub hasta: Option<i64>,
    pub causa: crate::ui::charts::CausaCorte,
}

/// Estado actual del router (última instantánea del sondeo).
#[server(endpoint = "current_status")]
pub async fn estado_actual() -> Result<EstadoVista, ServerFnError> {
    crate::auth::require_user().await?;
    let state = servidor::app_state()?;
    if !state.hgu.configurado() {
        return Ok(servidor::vista_sin_configurar(
            &state.catalogo,
            crate::series::now(),
        ));
    }
    let fichas = crate::dispositivos::servidor::para_pintar(&state.db).await;
    let p = &state.poller;
    let ultimo = crate::series::ultimo_corte(&state.db)
        .await
        .map_err(servidor::interno)?;
    let muestra = crate::series::ultima_muestra(&state.db)
        .await
        .map_err(servidor::interno)?;
    let mut v = servidor::vista(
        p.latest(),
        p.error().map(|m| m.texto()),
        p.healthy(),
        ultimo,
        muestra,
        &state.catalogo,
        crate::series::now(),
    );
    crate::dispositivos::servidor::poner(&mut v, &fichas);
    v.web_router = crate::instancia::direccion_router(&state.db).await;
    Ok(v)
}

/// Muestras del `rango` (hasta ahora).
#[server(endpoint = "series")]
pub async fn series(rango: Rango) -> Result<Vec<SampleVista>, ServerFnError> {
    crate::auth::require_user().await?;
    let state = servidor::app_state()?;
    let muestras = crate::series::query(&state.db, servidor::rango(rango))
        .await
        .map_err(servidor::interno)?;
    Ok(muestras
        .into_iter()
        .map(|s| SampleVista {
            ts: s.ts,
            rx_bps: s.rx_bps,
            tx_bps: s.tx_bps,
            load1: s.load1,
            ram_used_pct: s.ram_used_pct,
            clients: s.clients,
            wan_up: s.wan_up,
        })
        .collect())
}

/// Cortes de la conexión que tocan el `rango`.
#[server(endpoint = "outages")]
pub async fn cortes(rango: Rango) -> Result<Vec<CorteVista>, ServerFnError> {
    crate::auth::require_user().await?;
    let state = servidor::app_state()?;
    let cortes = crate::series::cortes(&state.db, servidor::rango(rango))
        .await
        .map_err(servidor::interno)?;
    Ok(cortes
        .into_iter()
        .map(|c| CorteVista {
            desde: c.desde,
            hasta: c.hasta,
            causa: servidor::causa(&c),
        })
        .collect())
}

#[cfg(feature = "ssr")]
pub(crate) mod servidor {
    use super::*;
    use crate::{
        poller::Snapshot,
        series::{Sample, WanEvento},
        ui::charts::{formato_decimal, formato_fecha_hora, formato_hora},
    };
    use catalogo::Catalogo;
    use hgu::models::WifiStatus;
    use std::net::Ipv4Addr;

    /// Distancia máxima entre la última muestra y la instantánea (3
    /// intervalos de 10 s).
    const MUESTRA_VIGENTE_S: i64 = 30;

    pub use crate::servidor::{app_state, interno};

    pub fn rango(r: Rango) -> crate::series::Rango {
        match r {
            Rango::Hora => crate::series::Rango::Hora,
            Rango::Dia => crate::series::Rango::Dia,
            Rango::Semana => crate::series::Rango::Semana,
        }
    }

    /// «las 14:05» si `ts` es de las últimas 20 h; «el 08/10 14:05» si no.
    fn cuando(ts: i64, ahora: i64) -> String {
        if ahora - ts < 20 * 3600 {
            t!("estado-cuando-hora", hora = formato_hora(ts, false))
        } else {
            t!("estado-cuando-fecha", fecha = formato_fecha_hora(ts, false))
        }
    }

    /// Etiqueta legible de un parámetro enumerado de `cbSetWifiAccPt` según el
    /// catálogo, o el código si no está.
    fn opcion(cat: &Catalogo, param: &str, codigo: &str) -> String {
        cat.funcion("cbSetWifiAccPt")
            .and_then(|f| f.parametro(param))
            .and_then(|p| p.opciones.iter().find(|(v, _)| v == codigo))
            .map_or_else(|| t!("estado-codigo", codigo = codigo), |(_, e)| e.clone())
    }

    /// Seguridades del RTF8316VW que el catálogo (del RTF8115VW) no tiene:
    /// solo para enseñarlas, no se ofrecen para escribir.
    const SEGURIDAD_OTROS_MODELOS: [(&str, &str); 2] =
        [("10", "WPA3-SAE"), ("11", "WPA2-PSK/WPA3-SAE")];

    /// Seguridad legible (`"3/4"` ⇒ «WPA2-PSK · AES») y si la red tiene clave
    /// (autenticación con clave o WEP). Las abiertas con OWE (`8`, y `9`, que
    /// admite también sin cifrar) no tienen clave.
    pub(super) fn seguridad(cat: &Catalogo, codigos: &str) -> (String, bool) {
        let (auth, enc) = codigos.split_once('/').unwrap_or((codigos, ""));
        let wep = matches!(enc, "1" | "2");
        match auth {
            "0" if !wep => return (t!("estado-wifi-abierta"), false),
            "8" => return (t!("estado-wifi-owe"), false),
            "9" => return (t!("estado-wifi-abierta-owe"), false),
            _ => {}
        }
        let mut texto = SEGURIDAD_OTROS_MODELOS
            .iter()
            .find(|(c, _)| *c == auth)
            .map_or_else(
                || opcion(cat, "authentication", auth),
                |(_, e)| (*e).to_owned(),
            );
        if !enc.is_empty() && enc != "0" {
            texto = format!("{texto} · {}", opcion(cat, "encryption", enc));
        }
        (texto, true)
    }

    /// «2.4GHz» ⇒ «2,4 GHz» (separador decimal del idioma).
    fn banda(b: &str) -> String {
        match b.strip_suffix("GHz").and_then(|n| n.parse::<f64>().ok()) {
            Some(n) => format!("{} GHz", formato_decimal(n, usize::from(n.fract() != 0.0))),
            None => b.replace("GHz", " GHz"),
        }
    }

    fn misma_mac(a: &str, b: &str) -> bool {
        a.eq_ignore_ascii_case(b)
    }

    /// Clave de orden por IP (las que no son IPv4, al final).
    fn orden_ip(ip: &str) -> (u32, String) {
        ip.parse::<Ipv4Addr>()
            .map_or((u32::MAX, ip.to_owned()), |a| (u32::from(a), String::new()))
    }

    /// «WiFi 5 GHz · SSID» de la estación `mac`, si está asociada.
    fn interfaz_wifi(wifi: &WifiStatus, mac: &str) -> Option<String> {
        let st = wifi.stations.iter().find(|s| misma_mac(&s.mac, mac))?;
        let ap = wifi.aps.iter().find(|a| a.id == st.ap_id);
        let radio = ap.and_then(|ap| wifi.radios.iter().find(|r| r.id == ap.radio_id));
        Some(match (radio, ap) {
            (Some(r), Some(ap)) => format!("WiFi {} · {}", banda(&r.band), ap.ssid),
            (None, Some(ap)) => format!("WiFi · {}", ap.ssid),
            _ => "WiFi".to_owned(),
        })
    }

    /// Por dónde llega la estación `mac`. El punto de acceso con el mismo id
    /// que su radio es la red principal; los demás son de invitados.
    fn via(wifi: &WifiStatus, mac: &str) -> Via {
        let Some(st) = wifi.stations.iter().find(|s| misma_mac(&s.mac, mac)) else {
            return Via::Cable;
        };
        match st.ap_id.as_str() {
            "0" => Via::Wifi24,
            "1" => Via::Wifi5,
            _ => Via::Invitados,
        }
    }

    /// Vista con el router sin configurar: sin datos ni avisos.
    pub fn vista_sin_configurar(cat: &Catalogo, ahora: i64) -> EstadoVista {
        EstadoVista {
            sin_configurar: true,
            ..vista(None, None, false, None, None, cat, ahora)
        }
    }

    /// Causa de un corte guardado, para la vista.
    pub fn causa(c: &WanEvento) -> crate::ui::charts::CausaCorte {
        use crate::{series::Motivo, ui::charts::CausaCorte};
        match (c.motivo, c.reinicio) {
            (Motivo::Wan, _) => CausaCorte::SinInternet,
            (Motivo::SinRespuesta, _) | (Motivo::Reinicio, None) => CausaCorte::SinRespuesta,
            (Motivo::Reinicio, Some(t)) => CausaCorte::Reinicio(t),
        }
    }

    /// Construye la vista a partir de la instantánea del sondeo (`snap`), el
    /// error del último ciclo, si el sondeo está sano, el último corte de la
    /// WAN registrado y la última muestra guardada.
    pub fn vista(
        snap: Option<Snapshot>,
        error: Option<String>,
        sano: bool,
        ultimo_corte: Option<WanEvento>,
        ultima_muestra: Option<Sample>,
        cat: &Catalogo,
        ahora: i64,
    ) -> EstadoVista {
        let mut avisos = Vec::new();
        let Some(s) = snap else {
            if let Some(e) = &error {
                avisos.push(Aviso {
                    nivel: Nivel::Error,
                    texto: t!("estado-aviso-sin-router", error = e.as_str()),
                });
            }
            return EstadoVista {
                ahora,
                at: None,
                router_ok: false,
                sin_configurar: false,
                error,
                modelo: String::new(),
                firmware: String::new(),
                internet_up: false,
                ip_publica: None,
                conexion_desde: None,
                caida_desde: None,
                encendido_desde: None,
                load: (0.0, 0.0, 0.0),
                ram_pct: 0.0,
                ram_total_kb: 0,
                clientes: 0,
                clientes_wifi: 0,
                hosts: Vec::new(),
                wifi: Vec::new(),
                lentos_at: None,
                bajada_bps: None,
                subida_bps: None,
                medido_hasta: ahora,
                avisos,
                fibra: None,
                puede_reiniciar: false,
                puede_fijar: false,
                web_router: String::new(),
            };
        };

        if !sano {
            let texto = match error.as_deref() {
                Some(e) => t!(
                    "estado-aviso-sin-router-desde-error",
                    cuando = cuando(s.at, ahora),
                    error = e
                ),
                None => t!(
                    "estado-aviso-sin-router-desde",
                    cuando = cuando(s.at, ahora)
                ),
            };
            avisos.push(Aviso {
                nivel: Nivel::Error,
                texto,
            });
        }
        if s.slow_error.is_some() {
            let texto = match s.slow_at {
                Some(t) => t!("estado-aviso-lentos-desde", cuando = cuando(t, ahora)),
                None => t!("estado-aviso-lentos"),
            };
            avisos.push(Aviso {
                nivel: Nivel::Aviso,
                texto,
            });
        }

        // La conexión a internet con la que leyó el sondeo; sin detectar,
        // basta cualquier conexión de datos arriba (como el gestor de
        // cambios), sin IP pública que mostrar.
        let wan = s
            .wan_intf
            .as_deref()
            .and_then(|n| s.wan.iter().find(|w| w.name == n));
        let internet_up = crate::changes::plan::wan_arriba(&s.wan, s.wan_intf.as_deref());
        if s.wan_intf.is_none() {
            avisos.push(Aviso {
                nivel: Nivel::Aviso,
                texto: t!("estado-internet-sin-detectar"),
            });
        }
        let encendido_desde = s.at - i64::try_from(s.summary.uptime_s).unwrap_or(i64::MAX);
        let (conexion_desde, caida_desde) = match ultimo_corte {
            Some(c) if !internet_up => (None, c.hasta.is_none().then_some(c.desde)),
            Some(WanEvento {
                hasta: Some(hasta), ..
            }) if internet_up && hasta >= encendido_desde => (Some(hasta), None),
            _ => (None, None),
        };

        let sm = &s.summary;
        let ram_pct = if sm.ram_total_kb == 0 {
            0.0
        } else {
            sm.ram_total_kb.saturating_sub(sm.ram_free_kb) as f32 / sm.ram_total_kb as f32 * 100.0
        };

        // Nombre del equipo: el de la lista de hosts o, si no lo trae, el de
        // su concesión.
        let nombre_de = |mac: &str| {
            let hosts = s.hosts.iter().filter(|h| misma_mac(&h.mac, mac));
            let leases = s.leases.iter().filter(|l| misma_mac(&l.mac, mac));
            hosts
                .map(|h| &h.hostname)
                .chain(leases.map(|l| &l.hostname))
                .find(|n| !n.is_empty())
                .cloned()
                .unwrap_or_default()
        };
        let fija = |mac: &str| s.statics.iter().any(|st| misma_mac(&st.mac, mac));
        let mut hosts: Vec<HostVista> = s
            .hosts
            .iter()
            .map(|h| HostVista {
                ip: h.ip.clone(),
                mac: h.mac.clone(),
                nombre: nombre_de(&h.mac),
                activo: h.active,
                fijo: fija(&h.mac),
                interfaz: h
                    .active
                    .then(|| interfaz_wifi(&s.wifi, &h.mac).unwrap_or_else(|| t!("estado-cable"))),
                via: if h.active {
                    via(&s.wifi, &h.mac)
                } else {
                    Via::Ninguna
                },
                rssi: s
                    .wifi
                    .stations
                    .iter()
                    .find(|st| h.active && misma_mac(&st.mac, &h.mac))
                    .and_then(|st| st.rssi),
                tipo: Tipo::default(),
                puesto: false,
                del_router: String::new(),
                visto: None,
                nuevo: false,
            })
            .collect();
        hosts.sort_by_key(|h| (!h.activo, orden_ip(&h.ip)));
        let clientes = hosts.iter().filter(|h| h.activo).count();
        let clientes_wifi = hosts
            .iter()
            .filter(|h| matches!(h.via, Via::Wifi24 | Via::Wifi5 | Via::Invitados))
            .count();

        let wifi: Vec<RedWifiVista> = s
            .wifi
            .aps
            .iter()
            .map(|ap| {
                let radio = s.wifi.radios.iter().find(|r| r.id == ap.radio_id);
                let radio_apagado = radio.is_some_and(|r| !r.enabled);
                let (seguridad, con_clave) = seguridad(cat, &ap.security);
                RedWifiVista {
                    ssid: ap.ssid.clone(),
                    banda: radio.map(|r| banda(&r.band)).unwrap_or_default(),
                    canal: radio.map(|r| r.channel.clone()).unwrap_or_default(),
                    activa: ap.enabled && !radio_apagado,
                    radio_apagado,
                    seguridad,
                    con_clave,
                    wps: ap.wps,
                    asociados: u32::try_from(
                        s.wifi
                            .stations
                            .iter()
                            .filter(|st| st.ap_id == ap.id)
                            .count(),
                    )
                    .unwrap_or(u32::MAX),
                }
            })
            .collect();

        let con_wps: Vec<&str> = wifi
            .iter()
            .filter(|r| r.activa && r.wps)
            .map(|r| r.ssid.as_str())
            .collect();
        if !con_wps.is_empty() {
            avisos.push(Aviso {
                nivel: Nivel::Aviso,
                texto: t!("estado-aviso-wps", redes = con_wps.join(", ")),
            });
        }
        if s.tr69_activo == Some(true) {
            avisos.push(Aviso {
                nivel: Nivel::Info,
                texto: t!("estado-aviso-tr69"),
            });
        }

        // La muestra solo vale si es de la misma lectura (o casi) que la
        // instantánea: tras un hueco, una tasa vieja parecería actual.
        let tasas = ultima_muestra
            .as_ref()
            .filter(|m| (s.at - m.ts).abs() <= MUESTRA_VIGENTE_S);
        let n = |v: usize| u32::try_from(v).unwrap_or(u32::MAX);
        EstadoVista {
            ahora,
            at: Some(s.at),
            router_ok: sano,
            sin_configurar: false,
            error,
            modelo: sm.model.clone(),
            firmware: sm.firmware.clone(),
            internet_up,
            ip_publica: wan.and_then(|w| w.ipv4).map(|ip| ip.to_string()),
            conexion_desde,
            caida_desde,
            encendido_desde: Some(encendido_desde),
            load: (sm.load1, sm.load5, sm.load15),
            ram_pct,
            ram_total_kb: sm.ram_total_kb,
            clientes: n(clientes),
            clientes_wifi: n(clientes_wifi),
            hosts,
            wifi,
            lentos_at: s.slow_at,
            bajada_bps: tasas.and_then(|m| m.rx_bps),
            subida_bps: tasas.and_then(|m| m.tx_bps),
            medido_hasta: if sano { ahora } else { s.at },
            avisos,
            fibra: s.fibra.as_ref().map(|f| FibraVista {
                estado: f.estado,
                modo_pon: f.modo_pon.clone(),
                rx_dbm: f.rx_dbm,
                tx_dbm: f.tx_dbm,
                temperatura_c: f.temperatura_c,
            }),
            puede_reiniciar: cat.funcion("cbReboot").is_some_and(|f| cat.escribible(f)),
            puede_fijar: cat
                .funcion("cbDhcpV4SvrPoolSetStatic")
                .is_some_and(|f| cat.escribible(f)),
            web_router: String::new(),
        }
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::{
        servidor::{seguridad, vista},
        *,
    };
    use crate::{
        poller::Snapshot,
        series::{Sample, WanEvento},
    };
    use catalogo::Catalogo;
    use hgu::models::{
        DhcpLease, LanHost, StaticLease, Summary, WanConn, WifiAp, WifiAssoc, WifiRadio, WifiStatus,
    };

    const AHORA: i64 = 1_791_417_600;

    fn host(ip: &str, mac: &str, activo: bool) -> LanHost {
        LanHost {
            ip: ip.into(),
            mac: mac.into(),
            hostname: String::new(),
            iface: "1:0".into(),
            active: activo,
        }
    }

    fn snapshot() -> Snapshot {
        Snapshot {
            at: AHORA - 5,
            summary: Summary {
                model: "RTF8115VW".into(),
                firmware: "fw".into(),
                hw: "REV5".into(),
                uptime_s: 3 * 86_400,
                load1: 0.5,
                load5: 0.4,
                load15: 0.3,
                ram_total_kb: 1000,
                ram_free_kb: 250,
                sys_time: 0,
            },
            wan: vec![WanConn {
                name: "ip2".into(),
                ip_intf_id: "2".into(),
                up: true,
                enabled: true,
                wan_type: "0".into(),
                app_mask: 3,
                ipv4: Some("203.0.113.6".parse().unwrap()),
            }],
            wan_intf: Some("ip2".into()),
            counters: Vec::new(),
            hosts: vec![
                host("192.168.1.100", "02:00:00:00:00:0B", true),
                host("192.168.1.74", "02:00:00:00:00:0a", true),
                host("192.168.1.99", "02:00:00:00:00:0c", false),
            ],
            leases: vec![
                DhcpLease {
                    ip: "192.168.1.100".into(),
                    mac: "02:00:00:00:00:0b".into(),
                    hostname: String::new(),
                    expires_s: Some(600),
                },
                DhcpLease {
                    ip: "192.168.1.74".into(),
                    mac: "02:00:00:00:00:0a".into(),
                    hostname: "servidor".into(),
                    expires_s: Some(60),
                },
            ],
            statics: vec![StaticLease {
                id: "0".into(),
                mac: "02:00:00:00:00:0A".into(),
                ip: "192.168.1.74".into(),
                enabled: true,
            }],
            wifi: WifiStatus {
                radios: vec![
                    WifiRadio {
                        id: "0".into(),
                        band: "2.4GHz".into(),
                        enabled: true,
                        channel: "auto".into(),
                    },
                    WifiRadio {
                        id: "1".into(),
                        band: "5GHz".into(),
                        enabled: false,
                        channel: "100".into(),
                    },
                ],
                aps: vec![
                    WifiAp {
                        id: "0".into(),
                        radio_id: "0".into(),
                        ssid: "casa".into(),
                        enabled: true,
                        security: "3/4".into(),
                        wps: true,
                    },
                    WifiAp {
                        id: "1".into(),
                        radio_id: "1".into(),
                        ssid: "casa-5".into(),
                        enabled: true,
                        security: "0/0".into(),
                        wps: true,
                    },
                ],
                stations: vec![WifiAssoc {
                    ap_id: "0".into(),
                    mac: "02:00:00:00:00:0b".into(),
                    rssi: Some(-50),
                }],
            },
            tr69_activo: Some(false),
            fibra: None,
            slow_at: Some(AHORA - 30),
            error: None,
            slow_error: None,
        }
    }

    fn cat() -> Catalogo {
        Catalogo::load().unwrap()
    }

    #[test]
    fn clientes_leases_y_wifi() {
        let v = vista(Some(snapshot()), None, true, None, None, &cat(), AHORA);
        assert!(v.router_ok);
        assert_eq!((v.clientes, v.clientes_wifi), (2, 1));
        assert_eq!(v.ram_pct, 75.0);
        // Activos primero, por IP numérica.
        let ips: Vec<&str> = v.hosts.iter().map(|h| h.ip.as_str()).collect();
        assert_eq!(ips, ["192.168.1.74", "192.168.1.100", "192.168.1.99"]);
        assert!(v.hosts[0].fijo, "la MAC se compara sin mayúsculas");
        assert_eq!(v.hosts[0].nombre, "servidor");
        assert_eq!(v.hosts[0].interfaz.as_deref(), Some("Cable"));
        assert_eq!(v.hosts[1].interfaz.as_deref(), Some("WiFi 2,4 GHz · casa"));
        assert_eq!(v.hosts[2].interfaz, None);
        // La reserva fija y su concesión son una sola fila.
        // Redes: seguridad legible, sin clave si es abierta, radio apagado.
        assert_eq!(v.wifi[0].seguridad, "WPA2-PSK · AES");
        assert!(v.wifi[0].con_clave && v.wifi[0].activa);
        assert_eq!(v.wifi[0].asociados, 1);
        assert_eq!(v.wifi[1].seguridad, "Abierta");
        assert!(!v.wifi[1].con_clave);
        assert!(v.wifi[1].radio_apagado && !v.wifi[1].activa);
        assert_eq!(v.wifi[1].banda, "5 GHz");
    }

    #[test]
    fn internet_sin_detectar_avisa_y_usa_cualquier_conexion_de_datos() {
        let v = vista(Some(snapshot()), None, true, None, None, &cat(), AHORA);
        assert!(v.internet_up);
        assert_eq!(v.ip_publica.as_deref(), Some("203.0.113.6"));
        assert!(!v.avisos.iter().any(|a| a.texto.contains("sin detectar")));

        let mut s = snapshot();
        s.wan_intf = None;
        let v = vista(Some(s.clone()), None, true, None, None, &cat(), AHORA);
        assert!(v.internet_up, "la conexión de datos está arriba");
        assert_eq!(v.ip_publica, None);
        let aviso = v
            .avisos
            .iter()
            .find(|a| {
                a.texto
                    .contains("No se ha detectado la conexión a internet")
            })
            .expect("aviso");
        assert_eq!(aviso.nivel, Nivel::Aviso);
        s.wan[0].up = false;
        let v = vista(Some(s), None, true, None, None, &cat(), AHORA);
        assert!(!v.internet_up);
    }

    /// Las seguridades del RTF8316VW se nombran aunque el catálogo no las
    /// tenga; las abiertas con OWE no llevan clave.
    #[test]
    fn seguridades_del_rtf8316vw() {
        let c = cat();
        assert_eq!(seguridad(&c, "3/4"), ("WPA2-PSK · AES".into(), true));
        assert_eq!(
            seguridad(&c, "11/4"),
            ("WPA2-PSK/WPA3-SAE · AES".into(), true)
        );
        assert_eq!(seguridad(&c, "10/4"), ("WPA3-SAE · AES".into(), true));
        assert!(!seguridad(&c, "8/4").1);
        assert!(!seguridad(&c, "9/0").1);
        assert!(!seguridad(&c, "8/4").0.contains("código"));
    }

    /// La fibra pasa a la vista tal cual, sin serie ni contraseñas (el
    /// modelo de `hgu` no las tiene); sin leerla, no hay fibra.
    #[test]
    fn la_fibra_pasa_a_la_vista() {
        let v = vista(Some(snapshot()), None, true, None, None, &cat(), AHORA);
        assert_eq!(v.fibra, None);
        let mut s = snapshot();
        s.fibra = Some(hgu::models::Fibra {
            estado: Some(5),
            modo_pon: Some("GPON/XGS-PON".into()),
            rx_dbm: Some(-17.3),
            tx_dbm: Some(3.0),
            temperatura_c: Some(42.7),
        });
        let v = vista(Some(s), None, true, None, None, &cat(), AHORA);
        assert_eq!(
            v.fibra,
            Some(FibraVista {
                estado: Some(5),
                modo_pon: Some("GPON/XGS-PON".into()),
                rx_dbm: Some(-17.3),
                tx_dbm: Some(3.0),
                temperatura_c: Some(42.7),
            })
        );
    }

    #[test]
    fn avisos_de_wps_tr69_y_datos_lentos() {
        let mut s = snapshot();
        s.tr69_activo = Some(true);
        s.slow_error = Some(crate::changes::Motivo::de_router(&hgu::Error::Network(
            "x".into(),
        )));
        let v = vista(Some(s), None, true, None, None, &cat(), AHORA);
        let textos: Vec<&str> = v.avisos.iter().map(|a| a.texto.as_str()).collect();
        assert_eq!(textos.len(), 3, "{textos:?}");
        assert!(textos[0].contains("pueden ser antiguos"), "{textos:?}");
        assert!(textos[0].contains("la 0"), "{textos:?}");
        // Solo la red activa con WPS (la de 5 GHz tiene el radio apagado).
        assert!(
            textos[1].starts_with("El WPS está activo en casa."),
            "{textos:?}"
        );
        assert!(!textos[1].contains("casa-5"), "{textos:?}");
        assert_eq!(
            textos[2],
            "Telefónica puede cambiar los ajustes del router a distancia (TR-069)."
        );
        assert_eq!(v.avisos[2].nivel, Nivel::Info);
    }

    #[test]
    fn router_caido_con_datos_avisa_con_la_hora_del_ultimo() {
        let v = vista(
            Some(snapshot()),
            Some("error de red: tiempo agotado".into()),
            false,
            None,
            None,
            &cat(),
            AHORA,
        );
        assert!(!v.router_ok);
        assert_eq!(v.at, Some(AHORA - 5));
        let a = &v.avisos[0];
        assert_eq!(a.nivel, Nivel::Error);
        let hora = crate::ui::charts::formato_hora(AHORA - 5, false);
        assert!(
            a.texto
                .starts_with(&format!("No hay conexión con el router desde la {hora}")),
            "{}",
            a.texto
        );
        assert!(a.texto.contains("tiempo agotado"), "{}", a.texto);
    }

    #[test]
    fn sin_datos() {
        let v = vista(None, None, false, None, None, &cat(), AHORA);
        assert_eq!((v.at, v.error.clone()), (None, None));
        assert!(v.avisos.is_empty());
        let v = vista(
            None,
            Some("error de red: x".into()),
            false,
            None,
            None,
            &cat(),
            AHORA,
        );
        assert_eq!(
            v.avisos[0].texto,
            "No hay conexión con el router: error de red: x"
        );
    }

    #[test]
    fn tiempo_de_conexion() {
        let arranque = AHORA - 5 - 3 * 86_400;
        let con = |corte: Option<WanEvento>, up: bool| {
            let mut s = snapshot();
            s.wan[0].up = up;
            let v = vista(Some(s), None, true, corte, None, &cat(), AHORA);
            (v.conexion_desde, v.caida_desde, v.encendido_desde)
        };
        // Sin cortes registrados: solo el arranque del router.
        assert_eq!(con(None, true), (None, None, Some(arranque)));
        // Corte cerrado después del arranque: conectado desde que acabó.
        let cerrado = WanEvento::wan(AHORA - 600, Some(AHORA - 300));
        assert_eq!(
            con(Some(cerrado.clone()), true),
            (Some(AHORA - 300), None, Some(arranque))
        );
        // Corte anterior al arranque: no dice nada de la conexión actual.
        let viejo = WanEvento::wan(arranque - 600, Some(arranque - 300));
        assert_eq!(con(Some(viejo), true), (None, None, Some(arranque)));
        // Caída: desde el corte abierto.
        let abierto = WanEvento::wan(AHORA - 120, None);
        assert_eq!(
            con(Some(abierto), false),
            (None, Some(AHORA - 120), Some(arranque))
        );
        // Caída sin corte abierto registrado (aún): no se sabe desde cuándo.
        assert_eq!(con(Some(cerrado), false), (None, None, Some(arranque)));
    }

    fn muestra(ts: i64) -> Sample {
        Sample {
            ts,
            rx_bps: Some(8e6),
            tx_bps: Some(1e6),
            load1: 0.5,
            ram_used_pct: 50.0,
            clients: Some(2),
            wan_up: true,
        }
    }

    #[test]
    fn tasas_solo_de_una_muestra_vigente() {
        let at = AHORA - 5;
        let con = |m: Sample, sano: bool| {
            let v = vista(Some(snapshot()), None, sano, None, Some(m), &cat(), AHORA);
            (v.bajada_bps, v.subida_bps)
        };
        assert_eq!(con(muestra(at), true), (Some(8e6), Some(1e6)));
        assert_eq!(con(muestra(at - 30), true), (Some(8e6), Some(1e6)));
        // De hace más de 3 intervalos: no se presenta como la tasa actual.
        assert_eq!(con(muestra(at - 31), true), (None, None));
        // Con el router caído se conserva la del último dato (la UI la
        // muestra como «Último dato»).
        assert_eq!(con(muestra(at), false), (Some(8e6), Some(1e6)));
        let v = vista(None, None, false, None, Some(muestra(at)), &cat(), AHORA);
        assert_eq!((v.bajada_bps, v.subida_bps), (None, None));
    }

    #[test]
    fn sin_router_los_tiempos_se_cuentan_hasta_el_ultimo_dato() {
        let corte = WanEvento::wan(AHORA - 600, Some(AHORA - 300));
        let v = vista(
            Some(snapshot()),
            None,
            true,
            Some(corte.clone()),
            None,
            &cat(),
            AHORA,
        );
        assert_eq!(v.medido_hasta, AHORA);
        let v = vista(
            Some(snapshot()),
            Some("error de red: x".into()),
            false,
            Some(corte),
            None,
            &cat(),
            AHORA + 3600,
        );
        // Una hora después sin datos: la conexión duró hasta el último dato.
        assert_eq!(v.medido_hasta, AHORA - 5);
        assert_eq!(v.medido_hasta - v.conexion_desde.unwrap(), 295);
    }
}
