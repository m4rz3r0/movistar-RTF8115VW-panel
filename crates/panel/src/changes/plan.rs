//! Planificación de cambios, sin E/S: carga a enviar, diff, inversa,
//! comparación con lo que muestra el router, validación y enmascarado.

use super::{CampoDiff, ChangeRequest, Diff, Motivo};
use catalogo::{
    Funcion, Parametro, Tipo, TipoParam,
    mask::{MASCARA, Mascara},
};
use hgu::{fmt::split_mac, xml::XmlNode};
use std::{
    collections::{BTreeMap, BTreeSet},
    net::Ipv4Addr,
};

/// Palabra que hay que escribir para reiniciar el router.
pub const PALABRA_REINICIO: &str = "REINICIAR";
/// Palabra para las demás acciones.
pub const PALABRA_ACCION: &str = "CONFIRMAR";
pub(super) const REBOOT: &str = "cbReboot";

mod lectura;
pub(crate) mod ranuras;
pub(crate) use lectura::identidad;
pub(super) use lectura::{Lectura, lectura_de};

// ------------------------------------------------------------- planes

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Operacion {
    Editar,
    Crear,
    Borrar,
    Accion,
}

impl Operacion {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Operacion::Editar => "editar",
            Operacion::Crear => "crear",
            Operacion::Borrar => "borrar",
            Operacion::Accion => "accion",
        }
    }

    pub(super) fn parse(s: &str) -> Option<Operacion> {
        [
            Operacion::Editar,
            Operacion::Crear,
            Operacion::Borrar,
            Operacion::Accion,
        ]
        .into_iter()
        .find(|o| o.as_str() == s)
    }
}

/// Un campo que cambia, con los valores en claro (solo en memoria; su
/// `Debug` tapa los de un secreto).
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Campo {
    pub(super) nombre: String,
    pub(super) antes: String,
    pub(super) despues: String,
    pub(super) secreto: bool,
    /// El router mostraba el campo: `antes` es su valor real.
    pub(super) leido: bool,
}

impl std::fmt::Debug for Campo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let valor = |v: &str| {
            if self.secreto {
                "***".to_owned()
            } else {
                v.to_owned()
            }
        };
        f.debug_struct("Campo")
            .field("nombre", &self.nombre)
            .field("antes", &valor(&self.antes))
            .field("despues", &valor(&self.despues))
            .field("secreto", &self.secreto)
            .field("leido", &self.leido)
            .finish()
    }
}

/// Cambio listo para escribir y comprobar. Su `Debug` enseña los nombres de
/// los valores y del payload, no los valores (llevan los secretos en claro).
#[derive(Clone)]
pub(super) struct Plan {
    pub(super) funcion: Funcion,
    pub(super) operacion: Operacion,
    pub(super) instancia: Option<String>,
    /// Valores de la petición, con los secretos sin tocar sustituidos por el
    /// valor actual (o quitados si no se conoce) y el id de la instancia.
    pub(super) valores: BTreeMap<String, String>,
    /// Lo que se envía (sin `sessionKey`).
    pub(super) payload: Vec<(String, String)>,
    pub(super) campos: Vec<Campo>,
    pub(super) lectura: Lectura,
    /// Al crear: ids de la lista antes de escribir. La instancia creada es la
    /// que aparece nueva (no la primera con esos valores: puede haber una
    /// igual de antes). `None` si no se leyó (cambios anteriores a v0.1.1).
    pub(super) ids_antes: Option<BTreeSet<String>>,
}

impl std::fmt::Debug for Plan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Plan")
            .field("funcion", &self.funcion.name)
            .field("operacion", &self.operacion)
            .field("instancia", &self.instancia)
            .field("valores", &self.valores.keys().collect::<Vec<_>>())
            .field(
                "payload",
                &self.payload.iter().map(|(k, _)| k).collect::<Vec<_>>(),
            )
            .field("campos", &self.campos)
            .field("lectura", &self.lectura)
            .field("ids_antes", &self.ids_antes)
            .finish()
    }
}

/// Valor de `nombre` en `m`: primero exacto, luego sin distinguir mayúsculas.
pub(crate) fn buscar<'a>(m: &'a BTreeMap<String, String>, nombre: &str) -> Option<&'a str> {
    m.get(nombre)
        .or_else(|| {
            m.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(nombre))
                .map(|(_, v)| v)
        })
        .map(String::as_str)
}

/// Iguales una vez normalizados: sin espacios en los extremos; IP y MAC sin
/// distinguir mayúsculas; los bytes en hexadecimal, además, sin ningún
/// espacio.
pub(super) fn iguales(p: Option<&Parametro>, a: &str, b: &str) -> bool {
    let (a, b) = (a.trim(), b.trim());
    match p.map(|p| p.tipo) {
        Some(TipoParam::Ip | TipoParam::Mac) => a.eq_ignore_ascii_case(b),
        Some(TipoParam::Hex) => sin_espacios(a).eq_ignore_ascii_case(&sin_espacios(b)),
        _ => a == b,
    }
}

/// `v` sin ningún espacio (los bytes en hexadecimal, como los manda la web).
pub(super) fn sin_espacios(v: &str) -> String {
    v.chars().filter(|c| !c.is_whitespace()).collect()
}

/// ¿El gestor trata `nombre` como secreto? Lo es por el catálogo o por la
/// máscara en cualquiera de sus dos niveles: un dato sensible (un usuario,
/// una URL) también va cifrado, enmascarado en el diff guardado y en los
/// registros, y bloqueado en la web básica, aunque en pantalla se vea en
/// claro ([`para_mostrar`]).
pub(super) fn es_secreto_param(f: &Funcion, m: &Mascara, nombre: &str) -> bool {
    es_credencial(f, m, nombre) || m.es_protegido(nombre)
}

/// ¿Es `nombre` una credencial (contraseña, clave, PIN), por el catálogo o
/// por la máscara? Solo esas van censuradas en pantalla y, vacías en una
/// petición, quieren decir «sin tocar»: un dato sensible vacío se borra.
pub(super) fn es_credencial(f: &Funcion, m: &Mascara, nombre: &str) -> bool {
    f.parametro(nombre)
        .is_some_and(|p| p.tipo == TipoParam::Secret)
        || m.es_secreto(nombre)
}

/// Comprueba el valor nuevo de un parámetro, con su
/// [`longitud`](catalogo::Parametro::longitud) si la tiene. Con `protegido`
/// (un secreto o un dato sensible, [`es_secreto_param`]) o un `secret` del
/// catálogo, el error no lleva el valor: acaba en la respuesta y puede
/// acabar en un registro.
pub(super) fn validar(p: &Parametro, v: &str, protegido: bool) -> Result<(), Motivo> {
    let n = &p.nombre;
    // Vacío, como lo deja mandar la web (un DNS secundario sin poner).
    if p.vacio && v.trim().is_empty() {
        return Ok(());
    }
    let ok = match p.tipo {
        TipoParam::Ip => v.trim().parse::<Ipv4Addr>().is_ok(),
        TipoParam::Mac => split_mac(v.trim()).is_some_and(|parts| {
            parts
                .iter()
                .all(|x| x.len() == 2 && x.bytes().all(|b| b.is_ascii_hexdigit()))
        }),
        TipoParam::Bool => matches!(v.trim(), "0" | "1"),
        TipoParam::Enum => p.opciones.iter().any(|(o, _)| o == v.trim()),
        TipoParam::Int => v.trim().parse::<i64>().is_ok(),
        TipoParam::Hex => {
            let h = sin_espacios(v);
            h.len().is_multiple_of(2) && h.bytes().all(|b| b.is_ascii_hexdigit())
        }
        TipoParam::Text | TipoParam::Secret => !v.chars().any(char::is_control),
    };
    let protegido = protegido || p.tipo == TipoParam::Secret;
    if let Some(l) = p.longitud.as_ref().filter(|l| ok && !l.admite(v)) {
        // La longitud, aunque sea de un secreto, no lo descubre.
        let m = if protegido {
            Motivo::new(VALOR_LONGITUD)
        } else {
            Motivo::new(VALOR_LONGITUD_CON_VALOR).con("valor", v)
        };
        return Err(con_longitud(m.con("campo", n), l));
    }
    if ok {
        Ok(())
    } else if protegido {
        Err(Motivo::new(VALOR_CARACTERES).con("campo", n))
    } else {
        Err(Motivo::new(VALOR_NO_VALIDO).con("campo", n).con("valor", v))
    }
}

/// Los argumentos de lo que admite una [`Longitud`](catalogo::Longitud)
/// (`$forma`, `$min`, `$max`, `$exactas`, `$ascii`, `$hex`): el texto de
/// cada idioma los junta («de 8 a 63 caracteres ASCII o 64 cifras
/// hexadecimales»).
fn con_longitud(m: Motivo, l: &catalogo::Longitud) -> Motivo {
    let lista = |v: &[usize]| v.iter().map(usize::to_string).collect::<Vec<_>>().join("/");
    let forma = match (l.exactas.as_slice(), l.min, l.max) {
        ([], Some(_), Some(_)) => "rango",
        ([], Some(_), None) => "minimo",
        ([], None, Some(_)) => "maximo",
        ([], None, None) => "nada",
        _ => "exactas",
    };
    m.con("forma", forma)
        .con("min", l.min.unwrap_or_default())
        .con("max", l.max.unwrap_or_default())
        .con("exactas", lista(&l.exactas))
        .con("ascii", if l.ascii { "si" } else { "no" })
        .con(
            "hex",
            if l.hex.is_empty() {
                "no".to_owned()
            } else {
                lista(&l.hex)
            },
        )
}

/// Motivos de [`validar`] y [`condicion_vacia`] (claves i18n).
pub(super) const VALOR_LONGITUD: &str = "motivo-valor-longitud";
pub(super) const VALOR_LONGITUD_CON_VALOR: &str = "motivo-valor-longitud-con-valor";
pub(super) const VALOR_CARACTERES: &str = "motivo-valor-caracteres";
pub(super) const VALOR_NO_VALIDO: &str = "motivo-valor-no-valido";
pub(super) const CONDICION_VACIA: &str = "motivo-condicion-vacia";

/// Campos hoja de un elemento.
pub(super) fn hojas(n: &XmlNode) -> BTreeMap<String, String> {
    n.children
        .iter()
        .filter(|c| c.children.is_empty() && c.tag != "Result" && c.tag != "ErrorString")
        .map(|c| (c.tag.clone(), c.text.clone()))
        .collect()
}

/// Elementos (hijos con hijos) de una respuesta, con las hojas de sus
/// elementos anidados (las ranuras de las IP reservadas de un pool DHCP,
/// [`catalogo::Parametro::ranuras`]) y las sueltas de la propia respuesta,
/// sin pisar las suyas; si no hay, la propia respuesta. Las sueltas cuentan
/// porque el RTF8316VW da al nivel de la respuesta lo que el RTF8115VW daba
/// dentro de su elemento (los ALG de `cbGetNatConfig`).
pub(super) fn elementos(n: &XmlNode) -> Vec<BTreeMap<String, String>> {
    let sueltas = hojas(n);
    let con_anidadas = |e: &XmlNode| {
        let mut m = hojas(e);
        for a in e.children.iter().filter(|c| !c.children.is_empty()) {
            for (k, v) in hojas(a) {
                m.entry(k).or_insert(v);
            }
        }
        for (k, v) in &sueltas {
            m.entry(k.clone()).or_insert_with(|| v.clone());
        }
        m
    };
    let v: Vec<_> = n
        .children
        .iter()
        .filter(|c| !c.children.is_empty())
        .map(con_anidadas)
        .collect();
    if v.is_empty() { vec![hojas(n)] } else { v }
}

/// Resultado de [`componer`].
pub(super) struct Compuesto {
    /// Valores de la petición con los secretos sin tocar resueltos.
    pub(super) efectivos: BTreeMap<String, String>,
    /// Carga a enviar.
    pub(super) payload: Vec<(String, String)>,
    /// Campos que cambian.
    pub(super) campos: Vec<Campo>,
    /// Secretos que la carga reenviaría desde la lectura sin que valga como
    /// clave: uno que el catálogo marca como tapado al leer
    /// ([`catalogo::Parametro::tapado`]) o uno que llega enmascarado
    /// ([`enmascarado`]). Reenviarlos podría borrar la clave del router: el
    /// gestor no escribe. Siempre vacío con `explicito` (ahí se omiten).
    pub(super) secretos_tapados: Vec<String>,
}

/// ¿Es una máscara y no una clave? La del panel, o solo asteriscos o puntos.
pub(crate) fn enmascarado(v: &str) -> bool {
    let v = v.trim();
    !v.is_empty() && (v == MASCARA || v.chars().all(|c| matches!(c, '*' | '•' | '●')))
}

/// ¿El valor leído (o guardado de una lectura) del secreto `p` no sirve para
/// reenviarlo? Si el catálogo lo marca como tapado al leer, vacío o
/// enmascarado; si no, solo enmascarado (uno vacío, como una clave WEP sin
/// usar, se reenvía tal cual).
fn no_reenviable(p: &Parametro, v: &str) -> bool {
    enmascarado(v) || (p.tapado && v.trim().is_empty())
}

/// ¿Casilla marcada? Así la da la lectura (`1`) o la manda la web (`on`).
fn marcada(v: &str) -> bool {
    matches!(v.trim(), "1" | "on")
}

/// Una condición activa con su valor vacío (o una MAC todo ceros) no
/// encaja con ningún dispositivo: el router deja de dar IP nueva a todos.
/// La desactiva en `efectivos`, venga de la petición o de la lectura, y así
/// sale también en el diff.
fn desactivar_condiciones_vacias(
    f: &Funcion,
    op: Operacion,
    actual: &BTreeMap<String, String>,
    efectivos: &mut BTreeMap<String, String>,
) {
    let valor = |efectivos: &BTreeMap<String, String>, k: &str| {
        efectivos
            .get(k)
            .map(String::as_str)
            .or_else(|| {
                (op == Operacion::Editar)
                    .then(|| buscar(actual, k))
                    .flatten()
            })
            .map(str::to_owned)
    };
    for p in &f.parametros {
        let Some(vn) = p.casilla.as_ref().and_then(|c| c.valor.as_deref()) else {
            continue;
        };
        if !valor(efectivos, &p.nombre).is_some_and(|v| marcada(&v)) {
            continue;
        }
        if valor_vacio(f, vn, &valor(efectivos, vn).unwrap_or_default()) {
            efectivos.insert(p.nombre.clone(), "0".to_owned());
        }
    }
}

/// ¿Vacío el valor `v` de la condición `vn`? Sin texto, o una MAC todo
/// ceros (la que la web pone por defecto).
fn valor_vacio(f: &Funcion, vn: &str, v: &str) -> bool {
    let es_mac = f.parametro(vn).is_some_and(|x| x.tipo == TipoParam::Mac);
    v.trim().is_empty() || (es_mac && v.chars().all(|c| matches!(c, '0' | ':' | '-' | ' ')))
}

/// Error si la petición activa una condición (una casilla con valor) que
/// no estaba activa y deja su valor vacío.
pub(super) fn condicion_vacia(
    f: &Funcion,
    actual: &BTreeMap<String, String>,
    valores: &BTreeMap<String, String>,
) -> Result<(), Motivo> {
    for p in &f.parametros {
        let Some(vn) = p.casilla.as_ref().and_then(|c| c.valor.as_deref()) else {
            continue;
        };
        let activa = valores.get(&p.nombre).is_some_and(|v| marcada(v));
        let ya_activa = buscar(actual, &p.nombre).is_some_and(marcada);
        let v = valores
            .get(vn)
            .map(String::as_str)
            .or_else(|| buscar(actual, vn))
            .unwrap_or_default();
        if activa && !ya_activa && valor_vacio(f, vn, v) {
            return Err(Motivo::new(CONDICION_VACIA)
                .con("campo", &p.nombre)
                .con("valor", vn));
        }
    }
    Ok(())
}

/// Une valores de la petición y valores actuales. No hace peticiones.
///
/// `explicito`: los valores son exactos (reversión o deshacer, con valores
/// anteriores reales): un secreto vacío se escribe vacío en vez de
/// entenderse como "sin tocar".
pub(super) fn componer(
    f: &Funcion,
    m: &Mascara,
    op: Operacion,
    actual: &BTreeMap<String, String>,
    valores: &BTreeMap<String, String>,
    explicito: bool,
) -> Compuesto {
    let ident = identidad(f);
    // Sin tocar (un secreto vacío o cualquier campo que llega enmascarado):
    // valor actual, o fuera si no se conoce. `MASCARA` nunca se escribe.
    let mut efectivos = BTreeMap::new();
    // Lo que se reenvía tal como lo da la lectura.
    let mut de_la_lectura = BTreeSet::new();
    for (k, v) in valores {
        let p = f.parametro(k);
        let vacio = !explicito && es_credencial(f, m, k) && v.trim().is_empty();
        if v == MASCARA || vacio {
            if let Some(cur) = buscar(actual, k) {
                efectivos.insert(k.clone(), cur.to_owned());
                de_la_lectura.insert(k.clone());
            }
            continue;
        }
        let v = match p.map(|p| p.tipo) {
            Some(TipoParam::Text | TipoParam::Secret) | None => v.clone(),
            Some(TipoParam::Hex) => sin_espacios(v),
            Some(_) => v.trim().to_owned(),
        };
        efectivos.insert(k.clone(), v);
    }
    desactivar_condiciones_vacias(f, op, actual, &mut efectivos);
    let mut payload = Vec::new();
    let mut secretos_tapados = Vec::new();
    // Con `explicito` (reversión o deshacer), un secreto que no sirve para
    // reenviarlo se omite: la vuelta atrás no se bloquea nunca por esto.
    let mut omitidos = BTreeSet::new();
    let cambiadas = ranuras::cambiadas(f, actual, &efectivos);
    let mut desactivados = Vec::new();
    for p in &f.parametros {
        // Un campo fijo va siempre con su valor (no se lee ni se cambia).
        if let Some(fijo) = &p.fijo {
            payload.push((p.nombre.clone(), fijo.clone()));
            continue;
        }
        // De las ranuras, solo las que cambian, enteras (la web manda solo
        // esa, con la IP y la máscara).
        if p.ranuras.is_some() {
            for i in &cambiadas {
                let k = ranuras::nombre(p, *i);
                if let Some(v) = efectivos
                    .get(&k)
                    .map(String::as_str)
                    .or_else(|| buscar(actual, &k))
                {
                    payload.push((k, v.to_owned()));
                }
            }
            continue;
        }
        // Lo que la web desactiva según otro campo (el valor de una
        // condición desmarcada) no viaja con el formulario.
        if let Some(d) = &p.depende
            && op != Operacion::Borrar
        {
            let de = efectivos.get(&d.de).map(String::as_str).or_else(|| {
                (op == Operacion::Editar)
                    .then(|| buscar(actual, &d.de))
                    .flatten()
            });
            if !d.activo(de) {
                desactivados.push(p.nombre.clone());
                continue;
            }
        }
        let (v, leido) = if let Some(v) = efectivos.get(&p.nombre) {
            (v.as_str(), de_la_lectura.contains(&p.nombre))
        } else if op == Operacion::Editar
            && let Some(cur) = buscar(actual, &p.nombre)
        {
            (cur, true)
        } else {
            continue;
        };
        let secreto = es_secreto_param(f, m, &p.nombre);
        // Lo que viene de una lectura: la de ahora, con `explicito` el valor
        // anterior que se guardó de la de entonces, o lo pedido si es lo
        // mismo que se lee (un dato sensible va en claro en el formulario y
        // vuelve tal cual) o una máscara (la de una foto de partida). Nadie
        // escribe `****` como usuario ni como clave a propósito.
        let como_lo_leido = buscar(actual, &p.nombre).is_some_and(|cur| cur == v);
        if secreto && (leido || explicito || como_lo_leido || enmascarado(v)) && no_reenviable(p, v)
        {
            if explicito {
                omitidos.insert(p.nombre.clone());
                continue;
            }
            secretos_tapados.push(p.nombre.clone());
        }
        // Una casilla va como la manda la web: `on` si está marcada y fuera
        // si no (el router la da por marcada si el campo llega).
        if p.casilla.is_some() {
            if marcada(v) {
                payload.push((p.nombre.clone(), "on".to_owned()));
            }
            continue;
        }
        payload.push((p.nombre.clone(), v.to_owned()));
    }
    for k in &omitidos {
        efectivos.remove(k);
    }
    // Lo desactivado no se escribe: tampoco sale en el resumen ni se
    // comprueba después.
    for k in &desactivados {
        efectivos.remove(k);
    }
    let secreto =
        |k: &str, a: &str, b: &str| es_secreto_param(f, m, k) || m.oculta(k, a) || m.oculta(k, b);
    let mut campos = Vec::new();
    if op == Operacion::Borrar {
        payload.push(("del".into(), "DEL".into()));
        for p in &f.parametros {
            if ident.contains(&p.nombre)
                || efectivos.contains_key(&p.nombre)
                || omitidos.contains(&p.nombre)
            {
                continue;
            }
            if let Some(cur) = buscar(actual, &p.nombre) {
                campos.push(Campo {
                    nombre: p.nombre.clone(),
                    antes: cur.to_owned(),
                    despues: String::new(),
                    secreto: secreto(&p.nombre, cur, ""),
                    leido: true,
                });
            }
        }
    } else {
        // Cada parámetro por su nombre; los de ranuras, por las suyas.
        let nombres = f.parametros.iter().flat_map(|p| {
            let de_p: Vec<&str> = if p.ranuras.is_some() {
                ranuras::en(f, p, &efectivos)
                    .into_iter()
                    .map(|(k, _)| k)
                    .collect()
            } else {
                vec![p.nombre.as_str()]
            };
            de_p.into_iter().map(move |k| (k, p))
        });
        for (nombre, p) in nombres {
            let Some(v) = efectivos.get(nombre) else {
                continue;
            };
            if ident.contains(nombre) && op != Operacion::Accion {
                continue;
            }
            let cur = buscar(actual, nombre);
            let antes = cur.unwrap_or_default();
            if op != Operacion::Accion && iguales(Some(p), antes, v) {
                continue;
            }
            campos.push(Campo {
                nombre: nombre.to_owned(),
                antes: antes.to_owned(),
                despues: v.clone(),
                secreto: secreto(nombre, antes, v),
                leido: cur.is_some(),
            });
        }
    }
    Compuesto {
        efectivos,
        payload,
        campos,
        secretos_tapados,
    }
}

/// Petición que deshace `plan` (`None` si no se puede: acciones, o sin
/// valores anteriores conocidos).
pub(super) fn inversa(plan: &Plan) -> Option<ChangeRequest> {
    let f = &plan.funcion;
    let ids = identidad(f);
    let id_param = f.lista.as_ref().map(|l| l.id_param.as_str());
    // Lo que identifica la instancia (el id de la lista va en `instancia`).
    let mut valores: BTreeMap<String, String> = plan
        .valores
        .iter()
        .filter(|(k, _)| ids.contains(*k) && Some(k.as_str()) != id_param)
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let anteriores: Vec<(String, String)> = plan
        .campos
        .iter()
        .filter(|c| c.leido)
        .map(|c| (c.nombre.clone(), c.antes.clone()))
        .collect();
    let (instancia, borrar) = match plan.operacion {
        Operacion::Accion => return None,
        Operacion::Editar if anteriores.is_empty() => return None,
        Operacion::Editar => {
            valores.extend(anteriores);
            (plan.instancia.clone(), false)
        }
        Operacion::Crear => (Some(plan.instancia.clone()?), true),
        Operacion::Borrar => {
            valores.extend(anteriores);
            (None, false)
        }
    };
    // La baja de una regla del cortafuegos se anota con la función que se
    // envía (la de quitar): la «sin ping» vuelve con su alta, una regla del
    // editor con la suya y un filtro, con el alta de filtros.
    let funcion = match (plan.operacion, &plan.lectura) {
        (Operacion::Borrar, Lectura::Cortafuegos) => {
            use hgu::cortafuegos as cf;
            if cf::es_de_filtro(&f.name) {
                cf::ALTA_FILTRO.to_owned()
            } else if f.name == cf::ALTA_REGLA {
                cf::ALTA_REGLA.to_owned()
            } else {
                cf::ALTA.to_owned()
            }
        }
        _ => f.name.clone(),
    };
    // La baja de una regla del cortafuegos va atada al filtro donde se creó
    // (un filtro no tiene `belong`: sin identidad).
    let identidad = match (plan.operacion, &plan.lectura) {
        (Operacion::Crear, Lectura::Cortafuegos) => {
            let belong = super::especiales::BELONG_CORTAFUEGOS;
            plan.valores
                .get(belong)
                .map(|fid| (belong.to_owned(), fid.clone()))
                .into_iter()
                .collect()
        }
        _ => BTreeMap::new(),
    };
    Some(ChangeRequest {
        funcion,
        instancia,
        valores,
        borrar,
        identidad,
    })
}

/// Motivo de [`Comprobacion::Difiere`]: un campo que el router no tiene
/// como se escribió (`$campo`, `$esperado`, `$leido`).
pub(super) const DIFIERE_CAMPO: &str = "motivo-difiere-campo";

/// Qué muestra el router respecto a un plan.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Comprobacion {
    /// Coincide; con la instancia nueva si se creó una.
    Coincide(Option<String>),
    /// No hay forma de comprobarlo (sin lectura o sin campos comparables).
    Limitada,
    /// No coincide (motivos, secretos enmascarados).
    Difiere(Vec<Motivo>),
    /// No se pudo leer el estado del router (error transitorio).
    SinLectura(Motivo),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lado {
    Nuevo,
    Anterior,
}

/// Compara los campos del plan (lado `lado`) con lo que muestra el router.
/// `Limitada` si el router no muestra ninguno.
pub(super) fn comparar(
    f: &Funcion,
    campos: &[Campo],
    actual: &BTreeMap<String, String>,
    lado: Lado,
) -> Comprobacion {
    let mut comparados = 0;
    let mut fallos = Vec::new();
    for c in campos {
        if lado == Lado::Anterior && !c.leido {
            continue;
        }
        let Some(leido) = buscar(actual, &c.nombre) else {
            continue;
        };
        // Uno que el router da tapado al leer no se puede comprobar: lo que
        // lee no es su valor (cuentan los demás campos del paso).
        if f.parametro(&c.nombre).is_some_and(|p| p.tapado) {
            continue;
        }
        comparados += 1;
        let esperado = match lado {
            Lado::Nuevo => &c.despues,
            Lado::Anterior => &c.antes,
        };
        if !iguales(f.parametro(&c.nombre), leido, esperado) {
            // Las comillas las pone el texto de cada idioma.
            let ver = |v: &str| {
                if c.secreto {
                    MASCARA.to_owned()
                } else {
                    v.to_owned()
                }
            };
            fallos.push(
                Motivo::new(DIFIERE_CAMPO)
                    .con("campo", &c.nombre)
                    .con("esperado", ver(esperado))
                    .con("leido", ver(leido)),
            );
        }
    }
    if comparados == 0 {
        Comprobacion::Limitada
    } else if fallos.is_empty() {
        Comprobacion::Coincide(None)
    } else {
        Comprobacion::Difiere(fallos)
    }
}

/// ¿Hay internet? Con `Some(n)` (la conexión a internet detectada o elegida
/// a mano), la conexión `n` está arriba. Con `None` (sin detectar), alguna
/// conexión de datos (ni televisión ni telefonía) está arriba con IPv4: la
/// red de seguridad del gestor nunca se apaga por no saber cuál es.
pub fn wan_arriba(conns: &[hgu::models::WanConn], wan: Option<&str>) -> bool {
    match wan {
        Some(n) => conns.iter().any(|c| c.name == n && c.up),
        None => conns
            .iter()
            .any(|c| c.es_de_datos() && c.up && c.ipv4.is_some()),
    }
}

pub(super) fn palabra_requerida(f: &Funcion) -> Option<&'static str> {
    match f.tipo {
        Tipo::Accion if f.name == REBOOT => Some(PALABRA_REINICIO),
        Tipo::Accion => Some(PALABRA_ACCION),
        _ => None,
    }
}

/// Diff para mostrar y guardar: secretos enmascarados.
pub(super) fn visible(campos: &[Campo]) -> Diff {
    let ver = |c: &Campo, v: &str| {
        if c.secreto {
            MASCARA.to_owned()
        } else {
            v.to_owned()
        }
    };
    Diff {
        campos: campos
            .iter()
            .map(|c| CampoDiff {
                nombre: c.nombre.clone(),
                antes: ver(c, &c.antes),
                despues: ver(c, &c.despues),
                secreto: c.secreto,
                sensible: false,
            })
            .collect(),
    }
}

/// Diff para la pantalla (la confirmación de un cambio): solo las
/// credenciales enmascaradas ([`es_credencial`], o un valor que la máscara
/// censura en pantalla); los datos sensibles, en claro y marcados
/// `sensible` (su `Debug` los sigue tapando). No se guarda: lo guardado es
/// [`visible`].
pub(super) fn para_mostrar(f: &Funcion, m: &Mascara, campos: &[Campo]) -> Diff {
    let mut d = visible(campos);
    for (cd, c) in d.campos.iter_mut().zip(campos) {
        let credencial = es_credencial(f, m, &c.nombre)
            || m.oculta_en_pantalla(&c.nombre, &c.antes)
            || m.oculta_en_pantalla(&c.nombre, &c.despues);
        if c.secreto && !credencial {
            cd.antes = c.antes.clone();
            cd.despues = c.despues.clone();
            cd.secreto = false;
            cd.sensible = true;
        }
    }
    d
}

/// Resumen del diff para los registros (secretos enmascarados).
pub(super) fn resumen(campos: &[Campo]) -> String {
    visible(campos)
        .campos
        .iter()
        .map(|c| format!("{}: «{}» → «{}»", c.nombre, c.antes, c.despues))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_sensibles;
