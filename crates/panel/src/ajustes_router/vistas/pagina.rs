//! La página de un tema tal como la pinta el navegador: resumen y elementos.

use super::{AjusteVista, DispositivoVista, EstadoLectura};
use crate::ui::comun::EstadoVisual;
use crate::validacion_real::Desactivadas;
use ajustes::ValorLegible;
use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;

/// Todo lo que pinta la página de un tema, de una sola lectura: la franja
/// de resumen, los elementos (cada uno con el detalle completo de sus
/// ajustes) y las acciones sobre varios elementos.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaginaTema {
    /// Identificador corto del tema (`wifi`).
    pub tema: String,
    /// El panel está en modo solo lectura: se ve todo, no se cambia nada.
    pub solo_lectura: bool,
    /// El router es de un modelo comprobado a medias: la cabecera lo dice.
    #[serde(default)]
    pub modelo_parcial: Option<crate::validacion_real::ModeloParcial>,
    /// Hay foto de partida: la cabecera enlaza a su comparación.
    pub foto_de_partida: bool,
    /// En el orden del catálogo. Un ajuste que no está en ningún elemento
    /// declarado es un elemento por sí solo.
    pub elementos: Vec<ElementoVista>,
    /// Acciones sobre varios elementos del tema.
    pub acciones: Vec<AccionVista>,
    /// Cuánto hace que se leyó del router lo que se enseña (lo más antiguo
    /// que salió de la caché corta), en segundos.
    #[serde(default)]
    pub leido_hace_s: u64,
    /// La red de casa, en las páginas con listas (Puertos y Red local): da
    /// nombre al destino de cada regla, dice qué dispositivos hay y deja
    /// validar una regla o una IP fija antes de enviarla.
    #[serde(default)]
    pub red: Option<RedCasa>,
    /// La web del propio router: lo que el panel no cambia se cambia ahí.
    #[serde(default)]
    pub web_router: String,
}

/// Las redes wifi con su contraseña ([`super::super::leer_wifi_para_pasar`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WifiParaPasar {
    /// Id del elemento (`red-5`) y su ajuste.
    pub redes: Vec<(String, AjusteVista)>,
    pub web_router: String,
}

/// La red de casa leída con la página. Cada parte, `None` si su lectura
/// falló (la lista se ve igual, con menos datos).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedCasa {
    /// Los dispositivos que conoce el router, los conectados primero.
    pub dispositivos: Option<Vec<DispositivoVista>>,
    /// IP y máscara del router en la red de casa.
    pub lan: Option<(Ipv4Addr, Ipv4Addr)>,
    /// Las IP de las IP fijas (para saber si el destino de una regla sigue
    /// en la red).
    pub ips_fijas: Option<Vec<String>>,
}

/// Un elemento de la página: una tarjeta (una red, una radio, un ajuste).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementoVista {
    /// Id del catálogo (`red-24`); su segmento de la dirección lo da
    /// [`crate::ui::rutas::elemento`].
    pub id: String,
    /// Prefijo de las claves de su primer ajuste (`ajuste-wifi-red_24`):
    /// con `-titulo`, su nombre.
    pub clave: String,
    /// Clave de traducción de su papel (`ajustes-papel-principal`).
    pub papel: Option<String>,
    /// Nombre de la red WiFi, si es una.
    pub ssid: Option<String>,
    /// Glifo de su tarjeta (`reloj`); sin él, los arcos de emisión de la
    /// WiFi.
    #[serde(default)]
    pub icono: Option<String>,
    pub estado: EstadoVisual,
    /// Texto de la insignia, ya traducido («Apagada»). Vacío si el
    /// elemento no tiene un estado que decir: entonces no hay insignia.
    pub texto_estado: String,
    pub interruptor: Option<InterruptorVista>,
    /// Como mucho [`ajustes::MAX_DATOS`], en el orden del catálogo.
    pub datos: Vec<DatoVista>,
    /// La recomendación pendiente más importante.
    pub recomendacion: Option<RecomendacionVista>,
    pub pie: PieVista,
    /// Detalle completo: sus ajustes con sus campos.
    pub ajustes: Vec<AjusteVista>,
    /// [`EstadoLectura::SinLeer`] si alguno de sus ajustes no se pudo leer.
    pub lectura: EstadoLectura,
    /// Ids de las acciones de [`PaginaTema::acciones`] que se le pueden
    /// aplicar.
    pub acciones: Vec<String>,
    /// Una acción propia del elemento que no es un campo («No responder al
    /// ping desde internet», en el cortafuegos), si la tiene.
    #[serde(default)]
    pub accion_propia: Option<AccionPropia>,
    /// Las funciones pendientes de validar que el servidor tiene desactivadas
    /// ([`crate::validacion_real`]): sus controles no salen.
    #[serde(default)]
    pub desactivadas: Desactivadas,
}

/// Una acción propia de un elemento, con su componente
/// ([`ElementoVista::accion_propia`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccionPropia {
    /// Id de la acción (`sin_ping`).
    pub id: String,
    /// Por qué no está disponible, ya traducido; `None`: disponible.
    pub motivo: Option<String>,
}

/// El interruptor de la cabecera de un elemento.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterruptorVista {
    /// Id del ajuste y del campo que escribe.
    pub ajuste: String,
    pub campo: String,
    pub encendido: bool,
    /// Clave de traducción del efecto al aplicarlo (`efecto-wifi_red`).
    pub efecto: Option<String>,
    /// Su nombre accesible encendido y apagado, ya traducidos, si el
    /// elemento tiene los suyos (`ajustes-interruptor-<elemento>-si`/`-no`:
    /// «Relé DNS activado»); sin ellos, «<nombre> encendida/apagada».
    #[serde(default)]
    pub etiquetas: Option<(String, String)>,
}

/// Un dato de la tarjeta.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatoVista {
    /// Clave de traducción de su nombre: la del campo
    /// (`ajuste-wifi-red_24-seguridad`) o la del derivado
    /// (`ajustes-dato-conectados`).
    pub clave: String,
    pub valor: ValorLegible,
    /// No tiene el valor recomendado.
    pub atencion: bool,
}

/// La recomendación principal de un elemento y el cambio que la aplica.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecomendacionVista {
    /// Qué pasa ahora («El WPS está activado: …»), ya traducido.
    pub problema: String,
    /// El porqué («Recomendado si…»), ya traducido.
    pub texto: String,
    /// Es un riesgo de seguridad: fondo ámbar.
    pub riesgo: bool,
    /// Texto del botón, ya traducido («Quitar el WPS»).
    pub boton: String,
    /// Lo que prepara el botón: ajuste, campo y valor legible.
    pub ajuste: String,
    pub campo: String,
    pub valor: String,
    /// Los lotes de Mejoras que cambian ese campo, por su clave de texto
    /// (`mejoras-lote-<id>`), en el orden del catálogo.
    #[serde(default)]
    pub lotes: Vec<String>,
    /// Solo informa: no tiene botón (lo que recomienda se hace con una
    /// acción propia del elemento, desde su detalle).
    #[serde(default)]
    pub informativa: bool,
    /// De dónde sale: las del campo al que apunta o, si no sale de un
    /// campo, las del elemento.
    #[serde(default)]
    pub fuentes: Vec<super::FuenteVista>,
    /// Clave de traducción de su respaldo (`fuentes-respaldo-criterio`).
    #[serde(default)]
    pub respaldo: Option<String>,
}

/// El pie de la tarjeta: información viva.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PieVista {
    /// Los dispositivos conectados (a una red WiFi), cada uno con su
    /// nombre en Red local si lo tiene.
    pub dispositivos: Vec<Option<String>>,
    /// Una nota ya traducida (lo que no se ve en sus redes).
    pub nota: Option<String>,
    /// Desde cuándo está apagada (segundos Unix), si se apagó desde el
    /// panel y sigue así.
    #[serde(default)]
    pub apagada_desde: Option<i64>,
}

/// Una acción sobre varios elementos.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccionVista {
    pub id: String,
    /// Clave de traducción del botón (`ajustes-accion-quitar_wps`).
    pub clave: String,
    /// Botón de peligro, con confirmación.
    pub peligro: bool,
}

impl PaginaTema {
    /// Los ajustes de todos sus elementos, en orden.
    pub fn ajustes(&self) -> impl Iterator<Item = &AjusteVista> {
        self.elementos.iter().flat_map(|e| e.ajustes.iter())
    }
}
