//! Tipos del catálogo de funciones (`funciones.toml`).

use serde::{Deserialize, Serialize};

/// Una función de gestión del router: una llamada `cb*.xml` de la interfaz
/// avanzada, una URL `*.cmd|.cgi|.wl` de la básica o una página `.asp`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Funcion {
    /// Nombre con el que se invoca: `cbGetWifi`, `te_wifi.wl`,
    /// `te_puertos.cmd?action=add`, `restoreinfo.cgi`, `upload/cfgupload.asp`…
    pub name: String,
    /// La CGI a la que se manda, si no es `name`: la web usa a veces una
    /// misma CGI para dos cosas con campos distintos (`cbSetQueue`: el
    /// estado de cada cola y la cola por defecto), que en el catálogo son
    /// dos funciones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cgi: Option<String>,
    /// Área del explorador.
    pub area: Area,
    /// De qué parte de la interfaz del router sale.
    pub origen: Origen,
    /// Lectura, escritura o acción.
    pub tipo: Tipo,
    /// Página de la que se saca el `sessionKey` (y donde vive la función).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pagina: Option<String>,
    /// Qué hace, en español.
    pub descripcion: String,
    /// Parámetros que acepta.
    #[serde(default, rename = "parametro", skip_serializing_if = "Vec::is_empty")]
    pub parametros: Vec<Parametro>,
    /// Lectura que devuelve lo que esta función escribe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lectura_pareada: Option<LecturaPareada>,
    /// Cómo se enumeran y seleccionan las instancias, si es una lista.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lista: Option<Lista>,
    /// Riesgo de usarla (determina cuánto dura la vigilancia tras un
    /// cambio, si se vigila).
    pub riesgo: Riesgo,
    /// Si puede cortar el acceso del panel al router (o la conexión a
    /// internet), que es lo que decide si un cambio se vigila. Obligatorio
    /// en las escrituras y acciones; las lecturas no lo llevan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acceso: Option<Acceso>,
    /// Motivo por el que el panel no la invoca nunca.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bloqueada: Option<String>,
    /// Si se ha comprobado en el router real (solo escrituras y acciones):
    /// la referencia de la prueba (`"ida y vuelta"`) o `false`. Sin el
    /// campo, como `false`: el panel no la usa (ver
    /// [`Funcion::comprobada`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comprobada: Option<Comprobacion>,
    /// Lo mismo en otros modelos de router, por su `ModelName`
    /// (`comprobada_en = { RTF8316VW = "ida y vuelta" }`): `comprobada` es
    /// la de [`MODELO_BASE`]. Un modelo que no está aquí no la escribe (ver
    /// [`Funcion::comprobada_para`]).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub comprobada_en: std::collections::BTreeMap<String, Comprobacion>,
}

/// El modelo en el que se comprobó el catálogo: el que dice `comprobada`.
pub const MODELO_BASE: &str = "RTF8115VW";

/// El campo `comprobada` de una escritura o acción.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Comprobacion {
    /// Comprobada en el router real: la referencia de la prueba.
    Referencia(String),
    /// `false`: sin comprobar. `true` no vale (falta la referencia).
    Valor(bool),
}

impl Funcion {
    /// La CGI a la que se manda: [`Funcion::cgi`] o, sin él, el nombre.
    pub fn cgi(&self) -> &str {
        self.cgi.as_deref().unwrap_or(&self.name)
    }

    /// ¿Se ha comprobado en el router real? Es la lista blanca de lo que el
    /// panel escribe: falla cerrada, así que sin el campo (o con `false`),
    /// no. Una lectura no escribe: no cuenta.
    pub fn comprobada(&self) -> bool {
        matches!(self.comprobada, Some(Comprobacion::Referencia(_)))
    }

    /// ¿Se ha comprobado en el router real del modelo `modelo`? En
    /// [`MODELO_BASE`], [`Funcion::comprobada`]; en otro, su entrada de
    /// `comprobada_en`. Falla cerrada: un modelo sin entrada, no.
    pub fn comprobada_para(&self, modelo: &str) -> bool {
        if modelo == MODELO_BASE {
            return self.comprobada();
        }
        matches!(
            self.comprobada_en.get(modelo),
            Some(Comprobacion::Referencia(_))
        )
    }

    /// Parámetro por nombre. El de una ranura (`<nombre>_<i>`,
    /// [`Parametro::ranuras`]) da el parámetro de sus ranuras.
    pub fn parametro(&self, nombre: &str) -> Option<&Parametro> {
        self.parametros
            .iter()
            .find(|p| p.nombre == nombre)
            .or_else(|| self.ranura(nombre).map(|(p, _)| p))
    }

    /// La carga `payload` (hecha con los nombres del catálogo) como la manda
    /// la web del modelo `modelo`: cada parámetro con su nombre y su valor
    /// de allí, y fuera los que su formulario no lleva
    /// ([`Parametro::nombre_en`], [`Parametro::valor_en`]). Lo que no es un
    /// parámetro del catálogo (`del`) pasa tal cual.
    pub fn carga_para(
        &self,
        modelo: &str,
        payload: Vec<(String, String)>,
    ) -> Vec<(String, String)> {
        payload
            .into_iter()
            .filter_map(|(k, v)| match self.parametro(&k) {
                Some(p) if p.nombre == k => p
                    .nombre_en(modelo)
                    .map(|n| (n.to_owned(), p.valor_en(modelo, &v))),
                // Una ranura (`<nombre>_<i>`) va o no va con su parámetro.
                Some(p) => p.nombre_en(modelo).map(|_| (k, v)),
                None => Some((k, v)),
            })
            .collect()
    }

    /// Pone en `leidos` (los valores de una lectura del modelo `modelo`,
    /// por nombre de elemento) los nombres y los valores del catálogo: lo
    /// que ese modelo da con otro nombre ([`Parametro::en`]) queda con el
    /// de aquí y con su valor de aquí, salvo que la lectura ya lo traiga
    /// con el nombre de aquí. Una sola vez por lectura: lo que cambia de
    /// valor sin cambiar de nombre no aguanta dos pasadas.
    pub fn con_nombres_del_catalogo(
        &self,
        modelo: &str,
        leidos: &mut std::collections::BTreeMap<String, String>,
    ) {
        for p in &self.parametros {
            let Some(alli) = p.en.get(modelo).and_then(|_| p.nombre_en(modelo)) else {
                continue;
            };
            if alli == p.nombre {
                if let Some(v) = leidos.get_mut(&p.nombre) {
                    *v = p.valor_de(modelo, v);
                }
            } else if !leidos.contains_key(&p.nombre)
                && let Some(v) = leidos.remove(alli)
            {
                leidos.insert(p.nombre.clone(), p.valor_de(modelo, &v));
            }
        }
    }

    /// El parámetro de ranuras y el índice de `nombre` (`<nombre>_<i>`, con
    /// `i` por debajo de [`Parametro::ranuras`]); `None` si no es una ranura.
    pub fn ranura(&self, nombre: &str) -> Option<(&Parametro, u8)> {
        let (base, i) = nombre.rsplit_once('_')?;
        let i: u8 = i.parse().ok().filter(|n: &u8| n.to_string() == i)?;
        let p = self.parametros.iter().find(|p| p.nombre == base)?;
        (i < p.ranuras?).then_some((p, i))
    }
}

macro_rules! area {
    ($($v:ident => $slug:literal, $etq:literal;)*) => {
        /// Área funcional (lateral del explorador).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Area {
            $(
                #[doc = $etq]
                $v,
            )*
        }

        impl Area {
            /// Todas las áreas, en el orden del explorador.
            pub const TODAS: &[Area] = &[$(Area::$v),*];

            /// Identificador corto (el mismo que en `funciones.toml` y en las URL).
            pub fn slug(&self) -> &'static str {
                match self { $(Area::$v => $slug,)* }
            }

            /// Área a partir de su identificador corto.
            pub fn from_slug(slug: &str) -> Option<Area> {
                match slug { $($slug => Some(Area::$v),)* _ => None }
            }

            /// Nombre para mostrar.
            pub fn etiqueta(&self) -> &'static str {
                match self { $(Area::$v => $etq,)* }
            }
        }
    };
}

area! {
    Wan => "wan", "WAN";
    LanDhcp => "lan_dhcp", "LAN/DHCP";
    Wifi => "wifi", "Wifi";
    Nat => "nat", "NAT";
    Cortafuegos => "cortafuegos", "Cortafuegos";
    Dns => "dns", "DNS";
    Ipv6 => "ipv6", "IPv6";
    Multicast => "multicast", "Multicast/IGMP";
    Qos => "qos", "QoS";
    Voip => "voip", "VoIP";
    Tr069 => "tr069", "TR-069";
    Usuarios => "usuarios", "Usuarios";
    Sistema => "sistema", "Sistema";
    Ocultas => "ocultas", "Ocultas";
}

/// De qué parte de la interfaz del router sale la función.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origen {
    /// Interfaz básica (`te_*.asp`).
    Basica,
    /// Interfaz avanzada enlazada desde el menú.
    Avanzada,
    /// Existe y funciona, pero ningún menú la enlaza (o está comentada).
    Oculta,
    /// Restos sin terminar: la página existe pero sus llamadas no responden.
    Incompleta,
}

/// Qué hace la función con el router.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    /// Solo lee.
    Lectura,
    /// Cambia configuración que una lectura pareada permite comprobar.
    Escritura,
    /// Dispara algo (reinicio, guardado, exportación…) sin estado comprobable.
    Accion,
}

/// Riesgo de usar la función.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Riesgo {
    /// Vigilancia de 30 s.
    Bajo,
    /// Vigilancia de 2 min.
    Medio,
    /// Vigilancia de 5 min.
    Alto,
}

/// Qué puede hacer una escritura con el acceso del panel al router, que
/// llega por la red de casa (normalmente por cable). Decide si el gestor de
/// cambios vigila el cambio: solo tiene sentido vigilar lo que puede dejar
/// al panel sin router (o la casa sin internet, que la vigilancia también
/// comprueba). Ante la duda, `PuedeCortar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acceso {
    /// Puede cortar el acceso o la conexión a internet: IP o máscara de la
    /// red local, DHCP, cortafuegos, rutas, WAN, reinicios… Se vigila.
    PuedeCortar,
    /// No toca nada por lo que pase el panel (cuentas de la web del router,
    /// voz, avisos al operador, nombres, hora…): se da por aplicado en
    /// cuanto la relectura confirma el valor nuevo, sin vigilancia.
    NoCorta,
    /// La WiFi: solo corta el acceso si el panel llega al router por WiFi.
    /// Se vigila salvo que el panel compruebe que va por cable.
    Wifi,
}

/// Parámetro de una función.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parametro {
    /// Nombre tal como se envía.
    pub nombre: String,
    /// Etiqueta para el formulario.
    pub etiqueta: String,
    pub tipo: TipoParam,
    /// Valores posibles `(valor, etiqueta)` de un `Enum`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opciones: Vec<(String, String)>,
    /// La página lo edita en varios campos `<nombre>-0..-n`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partido: Option<Partido>,
    /// Secreto que el router da tapado (vacío) al leerlo: lo leído no es
    /// su valor, así que una escritura que lo lleve tiene que traer el
    /// valor de quien la pide, y no se reenvía nunca desde la lectura.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tapado: bool,
    /// La web lo deja mandar vacío (un DNS secundario sin poner): vacío
    /// vale aunque su tipo pida otra cosa. Solo se pone a mano.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vacio: bool,
    /// Casilla de la página sin `value` (`<input type="checkbox">`): la web
    /// la manda como `on` si está marcada y no la manda si no lo está, y el
    /// router la da por marcada si el campo llega, valga lo que valga. El
    /// panel la lee como `0`/`1` y la escribe igual que la web.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub casilla: Option<Casilla>,
    /// Valor que la web manda siempre (un campo oculto) y la lectura no da:
    /// el panel lo envía con este valor y no lo enseña.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fijo: Option<String>,
    /// El router lo guarda en `ranuras` ranuras, `<nombre>_0` a
    /// `<nombre>_<ranuras - 1>`, dentro de un elemento anidado de la
    /// lectura (las IP reservadas de un pool DHCP). La web manda solo la
    /// ranura que cambia: el panel no reenvía las demás desde la lectura.
    /// Una ranura libre vale [`RANURA_LIBRE`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranuras: Option<u8>,
    /// La web lo desactiva (y `.serialize()` no lo manda) según otro campo:
    /// el valor de una condición mientras su casilla está desmarcada.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depende: Option<Depende>,
    /// Longitudes que admite un `text` o un `secret`, como las pone la web
    /// oficial (`maxlength` y sus comprobaciones) o, sin página, el estándar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitud: Option<Longitud>,
    /// Cómo va en la web de otro modelo, por su `ModelName`: con otro
    /// nombre (`en = { RTF8316VW = "remote_svr" }`, que es también como lo
    /// da su lectura), con otro nombre y otros valores
    /// (`{ nombre = "mirror_port", valores = [["4", "3"]] }`) o fuera del
    /// formulario (`en = { RTF8316VW = false }`). El panel trabaja con
    /// `nombre` y sus valores, y traduce al leer y al enviar (ver
    /// [`Parametro::nombre_en`]).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub en: std::collections::BTreeMap<String, EnModelo>,
    /// Solo lo manda la web de estos modelos: en los demás no va, aunque su
    /// lectura lo dé.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub solo_en: Vec<String>,
}

/// Cómo va un parámetro en la web de otro modelo ([`Parametro::en`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EnModelo {
    /// Con este nombre.
    Nombre(String),
    /// `false`: su formulario no lo manda. `true` no dice nada (no vale).
    Va(bool),
    /// Con otro nombre, otros valores o las dos cosas.
    Detalle(DetalleEn),
}

/// Nombre y valores de un parámetro en la web de otro modelo
/// ([`EnModelo::Detalle`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetalleEn {
    /// Su nombre allí, si es otro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nombre: Option<String>,
    /// Los valores que allí son otros: `(el del catálogo, el de allí)`. Los
    /// demás valen igual.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub valores: Vec<(String, String)>,
    /// `false`: allí no se puede dejar vacío aunque aquí sí
    /// ([`Parametro::vacio`]): su web no lo deja y el router se queda con
    /// lo que tenía.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vacio: Option<bool>,
}

impl Parametro {
    /// Nombre con el que va en la web del modelo `modelo`, o `None` si su
    /// formulario no lo manda ([`Parametro::en`], [`Parametro::solo_en`]).
    pub fn nombre_en(&self, modelo: &str) -> Option<&str> {
        if !self.solo_en.is_empty() && !self.solo_en.iter().any(|m| m == modelo) {
            return None;
        }
        match self.en.get(modelo) {
            Some(EnModelo::Nombre(n)) => Some(n),
            Some(EnModelo::Va(false)) => None,
            Some(EnModelo::Detalle(d)) => Some(d.nombre.as_deref().unwrap_or(&self.nombre)),
            Some(EnModelo::Va(true)) | None => Some(&self.nombre),
        }
    }

    /// ¿Se puede dejar vacío en el modelo `modelo`? Lo de
    /// [`Parametro::vacio`], salvo que ese modelo diga que no
    /// ([`DetalleEn::vacio`]).
    pub fn vacio_en(&self, modelo: &str) -> bool {
        self.vacio
            && !matches!(self.en.get(modelo), Some(EnModelo::Detalle(d)) if d.vacio == Some(false))
    }

    /// Los valores que cambian en el modelo `modelo` ([`DetalleEn::valores`]).
    fn valores_en(&self, modelo: &str) -> &[(String, String)] {
        match self.en.get(modelo) {
            Some(EnModelo::Detalle(d)) => &d.valores,
            _ => &[],
        }
    }

    /// El valor `v` del catálogo como va en la web del modelo `modelo`.
    pub fn valor_en(&self, modelo: &str, v: &str) -> String {
        self.valores_en(modelo)
            .iter()
            .find(|(aqui, _)| aqui == v)
            .map_or(v, |(_, alli)| alli)
            .to_owned()
    }

    /// El valor `v` leído en el modelo `modelo`, como el del catálogo.
    pub fn valor_de(&self, modelo: &str, v: &str) -> String {
        self.valores_en(modelo)
            .iter()
            .find(|(_, alli)| alli == v)
            .map_or(v, |(aqui, _)| aqui)
            .to_owned()
    }
}

/// Longitudes de un texto ([`Parametro::longitud`]), en bytes: un SSID son
/// 32 bytes, no 32 letras.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Longitud {
    /// Lo más corto que admite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<usize>,
    /// Lo más largo que admite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<usize>,
    /// Solo estas longitudes (una clave WEP: 5 o 13 caracteres).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exactas: Vec<usize>,
    /// También vale con exactamente tantas cifras hexadecimales como una de
    /// estas (una clave WPA de 64; una WEP de 10 o 26).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hex: Vec<usize>,
    /// Solo caracteres ASCII imprimibles (del espacio a `~`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ascii: bool,
}

impl Longitud {
    /// ¿Admite `v`?
    pub fn admite(&self, v: &str) -> bool {
        let n = v.len();
        let en_hex = self.hex.contains(&n) && v.bytes().all(|b| b.is_ascii_hexdigit());
        let en_texto = self.min.is_none_or(|m| n >= m)
            && self.max.is_none_or(|m| n <= m)
            && (self.exactas.is_empty() || self.exactas.contains(&n))
            && (!self.ascii || v.bytes().all(|b| (0x20..=0x7e).contains(&b)));
        en_hex || en_texto
    }
}

/// De qué depende que un campo vaya ([`Parametro::depende`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Depende {
    /// El parámetro del que depende.
    pub de: String,
    /// Valores de `de` con los que no va (`order` con la posición primera o
    /// última). Sin ellos, `de` es una casilla y va solo si está marcada.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub salvo: Vec<String>,
}

impl Depende {
    /// ¿Va el campo, si `de` vale `v`? Una casilla está marcada con `1` (lo
    /// leído) o `on` (lo que manda la web).
    pub fn activo(&self, v: Option<&str>) -> bool {
        let v = v.map(str::trim);
        if self.salvo.is_empty() {
            matches!(v, Some("1" | "on"))
        } else {
            v.is_none_or(|v| !self.salvo.iter().any(|s| s == v))
        }
    }
}

/// Valor de una ranura libre ([`Parametro::ranuras`]).
pub const RANURA_LIBRE: &str = "0.0.0.0";

/// Lo que acompaña a una casilla ([`Parametro::casilla`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Casilla {
    /// Parámetro con el valor de la condición que activa la casilla. Una
    /// condición activa con ese valor vacío (o una MAC todo ceros) no
    /// encaja con ningún dispositivo: el panel nunca la deja activa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valor: Option<String>,
}

/// Tipo del valor de un parámetro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoParam {
    /// Dirección IPv4 (o máscara).
    Ip,
    /// Dirección MAC.
    Mac,
    /// `0`/`1` (casilla).
    Bool,
    /// Uno de [`Parametro::opciones`].
    Enum,
    /// Entero.
    Int,
    /// Texto libre.
    Text,
    /// Bytes en hexadecimal, sin espacios (se quitan al escribir y no
    /// cuentan al comparar, como tampoco las mayúsculas).
    Hex,
    /// Secreto: nunca se muestra ni se registra.
    Secret,
}

/// Campo partido como lo hace `beforeSendForm` (tabs.js).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Partido {
    /// IPv4 en `-0..-3`, unida con `.`.
    Ip4,
    /// MAC en `-0..-5`, unida con `:`.
    Mac6,
}

/// Lectura que devuelve lo que escribe una función.
///
/// En `params`, un valor `{nombre}` se sustituye por el valor del parámetro
/// `nombre` de la escritura (normalmente el id de la instancia).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LecturaPareada {
    /// Función de lectura.
    pub funcion: String,
    /// Parámetros de la lectura.
    #[serde(default)]
    pub params: Vec<(String, String)>,
}

/// Cómo se enumeran las instancias de una lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lista {
    /// Parámetro que identifica la instancia (`*_id` o `*_0i`).
    pub id_param: String,
    /// Admite `all=ALL` para listar todas.
    #[serde(default)]
    pub all: bool,
    /// Admite `del=DEL` para borrar una instancia.
    #[serde(default)]
    pub del: bool,
}

#[cfg(test)]
mod tests {
    use super::Longitud;
    use crate::Catalogo;
    use std::collections::BTreeMap;

    const POR_MODELO: &str = r#"
[[funcion]]
name = "cbSetX"
area = "sistema"
origen = "avanzada"
tipo = "escritura"
pagina = "x.asp"
descripcion = "X"
riesgo = "bajo"
acceso = "no_corta"
comprobada = false

[[funcion.parametro]]
nombre = "servidor"
etiqueta = "Servidor"
tipo = "text"
en = { OTRO = "svr" }

[[funcion.parametro]]
nombre = "nota"
etiqueta = "Nota"
tipo = "text"
en = { OTRO = false }

[[funcion.parametro]]
nombre = "nuevo"
etiqueta = "Nuevo"
tipo = "text"
solo_en = ["OTRO"]

[[funcion.parametro]]
nombre = "igual"
etiqueta = "Igual"
tipo = "text"

[[funcion.parametro]]
nombre = "puerto"
etiqueta = "Puerto"
tipo = "text"
en = { OTRO = { nombre = "port", valores = [["4", "3"], ["8", "4"]] } }
"#;

    fn par(k: &str, v: &str) -> (String, String) {
        (k.to_owned(), v.to_owned())
    }

    /// La carga va con los nombres de la web de cada modelo: en el de
    /// partida, los del catálogo y sin lo que es solo de otro; en el otro,
    /// con su nombre, sin lo que su formulario no manda y con lo suyo.
    #[test]
    fn la_carga_va_como_la_manda_cada_modelo() {
        let c = Catalogo::from_toml(POR_MODELO).unwrap();
        let f = c.funcion("cbSetX").unwrap();
        let carga = || {
            vec![
                par("servidor", "a"),
                par("nota", "b"),
                par("nuevo", "c"),
                par("igual", "d"),
                par("del", "DEL"),
            ]
        };
        assert_eq!(
            f.carga_para(crate::MODELO_BASE, carga()),
            [
                par("servidor", "a"),
                par("nota", "b"),
                par("igual", "d"),
                par("del", "DEL")
            ]
        );
        assert_eq!(
            f.carga_para("OTRO", carga()),
            [
                par("svr", "a"),
                par("nuevo", "c"),
                par("igual", "d"),
                par("del", "DEL")
            ]
        );
        // Con otros valores: el 3.º puerto es 4 aquí y 3 allí; el 4.º, 8 y 4.
        for (aqui, alli) in [("1", "1"), ("4", "3"), ("8", "4"), ("0", "0")] {
            assert_eq!(
                f.carga_para("OTRO", vec![par("puerto", aqui)]),
                [par("port", alli)]
            );
            let mut m = BTreeMap::from([par("port", alli)]);
            f.con_nombres_del_catalogo("OTRO", &mut m);
            assert_eq!(m, BTreeMap::from([par("puerto", aqui)]));
        }
        assert_eq!(
            f.carga_para(crate::MODELO_BASE, vec![par("puerto", "4")]),
            [par("puerto", "4")]
        );
    }

    /// Lo que aquí puede ir vacío, en otro modelo quizá no.
    #[test]
    fn vacio_por_modelo() {
        let toml = POR_MODELO.replace(
            "en = { OTRO = \"svr\" }",
            "vacio = true\nen = { OTRO = { nombre = \"svr\", vacio = false } }",
        );
        let c = Catalogo::from_toml(&toml).unwrap();
        let p = c.funcion("cbSetX").unwrap().parametro("servidor").unwrap();
        assert!(p.vacio_en(crate::MODELO_BASE));
        assert!(!p.vacio_en("OTRO"));
        assert_eq!(p.nombre_en("OTRO"), Some("svr"));
        let igual = c.funcion("cbSetX").unwrap().parametro("igual").unwrap();
        assert!(!igual.vacio_en(crate::MODELO_BASE) && !igual.vacio_en("OTRO"));
    }

    /// Lo leído en otro modelo queda con los nombres del catálogo; en el de
    /// partida no cambia nada, y lo que ya viene con el nombre de aquí manda.
    #[test]
    fn lo_leido_queda_con_los_nombres_del_catalogo() {
        let c = Catalogo::from_toml(POR_MODELO).unwrap();
        let f = c.funcion("cbSetX").unwrap();
        let leidos = |v: &[(&str, &str)]| -> BTreeMap<String, String> {
            v.iter().map(|(k, v)| par(k, v)).collect()
        };
        let mut m = leidos(&[("svr", "a"), ("igual", "d")]);
        f.con_nombres_del_catalogo("OTRO", &mut m);
        assert_eq!(m, leidos(&[("servidor", "a"), ("igual", "d")]));
        let mut m = leidos(&[("svr", "a")]);
        f.con_nombres_del_catalogo(crate::MODELO_BASE, &mut m);
        assert_eq!(m, leidos(&[("svr", "a")]));
        let mut m = leidos(&[("svr", "a"), ("servidor", "z")]);
        f.con_nombres_del_catalogo("OTRO", &mut m);
        assert_eq!(m, leidos(&[("svr", "a"), ("servidor", "z")]));
    }

    /// `en` mal puesto no carga: el modelo de partida, el mismo nombre,
    /// `true`, el nombre de otro parámetro o una lectura.
    #[test]
    fn en_mal_puesto_no_carga() {
        assert!(Catalogo::from_toml(POR_MODELO).is_ok());
        for (bien, mal) in [
            (r#"en = { OTRO = "svr" }"#, r#"en = { RTF8115VW = "svr" }"#),
            (r#"en = { OTRO = "svr" }"#, r#"en = { OTRO = "servidor" }"#),
            (r#"en = { OTRO = "svr" }"#, r#"en = { OTRO = "igual" }"#),
            (r#"en = { OTRO = false }"#, r#"en = { OTRO = true }"#),
            (r#"solo_en = ["OTRO"]"#, r#"solo_en = [""]"#),
            (
                r#"nombre = "port", valores"#,
                r#"nombre = "igual", valores"#,
            ),
            (r#"[["4", "3"], ["8", "4"]]"#, r#"[["4", "3"], ["8", "3"]]"#),
            (
                r#"{ nombre = "port", valores = [["4", "3"], ["8", "4"]] }"#,
                "{}",
            ),
        ] {
            assert!(POR_MODELO.contains(bien), "{bien}");
            let toml = POR_MODELO.replacen(bien, mal, 1);
            assert!(Catalogo::from_toml(&toml).is_err(), "{mal}");
        }
        // En una lectura no tienen sentido.
        let lectura = POR_MODELO
            .replace("tipo = \"escritura\"", "tipo = \"lectura\"")
            .replace("acceso = \"no_corta\"\ncomprobada = false\n", "");
        let e = Catalogo::from_toml(&lectura).unwrap_err().to_string();
        assert!(e.contains("son de las escrituras"), "{e}");
    }

    #[test]
    fn longitud_admite() {
        let wpa = Longitud {
            min: Some(8),
            max: Some(63),
            hex: vec![64],
            ascii: true,
            ..Longitud::default()
        };
        assert!(wpa.admite("12345678") && wpa.admite(&"a".repeat(63)));
        assert!(wpa.admite(&"0f".repeat(32)));
        assert!(!wpa.admite("1234567") && !wpa.admite(&"g".repeat(64)));
        assert!(!wpa.admite("clave-con-ñ"));
        let wep = Longitud {
            exactas: vec![5, 13],
            hex: vec![10, 26],
            ascii: true,
            ..Longitud::default()
        };
        assert!(wep.admite("abcde") && wep.admite("0123456789") && !wep.admite("abcdef"));
        let ssid = Longitud {
            min: Some(1),
            max: Some(32),
            ..Longitud::default()
        };
        assert!(ssid.admite(&"ñ".repeat(16)) && !ssid.admite(&"ñ".repeat(17)));
    }
}
