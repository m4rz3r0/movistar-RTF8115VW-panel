//! Planificación de las escrituras y E/S con el router.

use super::especiales::{self, Especial};
use super::*;

impl ChangeManager {
    pub(super) fn funcion_escribible(&self, nombre: &str) -> Result<&Funcion, CambioError> {
        guardas(self.funcion_del_catalogo(nombre)?, false)
    }

    /// La función `nombre` del catálogo; `Invalida` si no está.
    pub(super) fn funcion_del_catalogo(&self, nombre: &str) -> Result<&Funcion, CambioError> {
        self.state
            .catalogo
            .funcion(nombre)
            .ok_or_else(|| CambioError::Invalida(Motivo::new(FUNCION_DESCONOCIDA).tecnico(nombre)))
    }

    /// `explicito`: valores exactos (reversión/deshacer; ver [`componer`]).
    pub(super) async fn planificar(
        &self,
        req: &ChangeRequest,
        explicito: bool,
    ) -> Result<Plan, CambioError> {
        let f = self.funcion_escribible_para(req)?;
        // La lista blanca: solo lo comprobado en el router real (el
        // catálogo). El deshacer y la reversión (`explicito`) vuelven a lo
        // que ya había y siguen.
        if !explicito && !self.state.catalogo.escribible(f) {
            return Err(CambioError::Bloqueada(Motivo::new(
                crate::validacion_real::SIN_COMPROBAR,
            )));
        }
        if let Some(e) = Especial::de(f) {
            return self.planificar_especial(e, f, req, explicito).await;
        }
        for k in req.valores.keys() {
            if f.parametro(k).is_none() {
                return Err(CambioError::Invalida(
                    Motivo::new(PARAMETRO_DESCONOCIDO).tecnico(format!("{}: {k}", f.name)),
                ));
            }
        }
        let op = match (f.tipo, &f.lista, req.borrar, &req.instancia) {
            (Tipo::Accion, _, false, _) => Operacion::Accion,
            (Tipo::Escritura, Some(l), true, Some(_)) if l.del => Operacion::Borrar,
            (_, _, true, _) => {
                return Err(CambioError::Invalida(
                    Motivo::new(NO_SE_BORRA).tecnico(f.name.clone()),
                ));
            }
            (_, Some(_), false, None) => Operacion::Crear,
            _ => Operacion::Editar,
        };
        let mut valores = req.valores.clone();
        // Lo que la web del modelo del router no manda (`en`, `solo_en`
        // del catálogo) no entra en el cambio: ni se envía ni se comprueba
        // después. El deshacer vuelve con lo que se guardó, que tampoco va.
        let modelo = self.state.catalogo.modelo();
        // Vacío donde ese modelo no lo deja (`vacio = false` en su `en`): el
        // router respondería que sí y se quedaría con lo que tenía. Pedido
        // a propósito, es un error; al deshacer (volver a un vacío de
        // antes), ese campo no se toca.
        let vacio_no_admitido = |k: &str, v: &str| {
            v.trim().is_empty()
                && f.parametro(k)
                    .is_some_and(|p| p.vacio && !p.vacio_en(&modelo))
        };
        if !explicito
            && let Some(k) = valores
                .iter()
                .find(|(k, v)| vacio_no_admitido(k, v))
                .map(|(k, _)| k)
        {
            return Err(CambioError::Invalida(
                Motivo::new(VACIO_NO_ADMITIDO)
                    .con("campo", k)
                    .con("modelo", &modelo),
            ));
        }
        valores.retain(|k, v| {
            f.parametro(k)
                .is_none_or(|p| p.nombre_en(&modelo).is_some())
                && !vacio_no_admitido(k, v)
        });
        if let Some(l) = &f.lista
            && op != Operacion::Accion
            && f.parametro(&l.id_param).is_some()
        {
            let id = req.instancia.as_deref().unwrap_or("-1");
            if valores.get(&l.id_param).is_some_and(|v| v != id) {
                return Err(CambioError::Invalida(
                    Motivo::new(ID_NO_COINCIDE).tecnico(l.id_param.clone()),
                ));
            }
            valores.insert(l.id_param.clone(), id.to_owned());
        }
        let lectura = lectura_de(f, &valores, req.instancia.as_deref())?;
        let actual = match op {
            Operacion::Crear | Operacion::Accion => BTreeMap::new(),
            Operacion::Editar | Operacion::Borrar => self
                .leer(&lectura)
                .await
                .map_err(|e| CambioError::router(&e))?,
        };
        if let Some(k) = identidad_cambiada(&req.identidad, &actual) {
            return Err(CambioError::InstanciaCambiada(
                Motivo::new(INSTANCIA_CAMBIADA)
                    .con("instancia", req.instancia.as_deref().unwrap_or("-"))
                    .tecnico(k),
            ));
        }
        // Activar una condición sin valor deja sin IP nueva a todos.
        if !explicito {
            condicion_vacia(f, &actual, &req.valores).map_err(CambioError::Invalida)?;
        }
        ranuras::preparar(f, op, explicito, &actual, &mut valores)
            .map_err(CambioError::Invalida)?;
        if !explicito {
            especiales::opcion_dhcp::preparar(f, op, &actual, &mut valores)
                .map_err(CambioError::Invalida)?;
            if f.name == especiales::hora_local::FUNCION {
                let zona = self.zona_del_router().await?;
                especiales::hora_local::preparar(&mut valores, zona)
                    .map_err(CambioError::Invalida)?;
            }
        }
        let Compuesto {
            efectivos,
            payload,
            campos,
            secretos_tapados,
        } = componer(f, &self.state.mascara, op, &actual, &valores, explicito);
        if !secretos_tapados.is_empty() {
            tracing::warn!(
                funcion = %f.name,
                parametros = ?secretos_tapados,
                "el router da vacíos o tapados unos secretos que la escritura reenviaría: \
                 no se escribe"
            );
            return Err(CambioError::Bloqueada(Motivo::new(BLOQUEO_SECRETO_TAPADO)));
        }
        if op == Operacion::Editar
            && let Some(c) = campos.iter().find(|c| !c.leido)
        {
            return Err(CambioError::Invalida(
                Motivo::new(SIN_VALOR_ANTERIOR).tecnico(c.nombre.clone()),
            ));
        }
        // Lo que viene del router (reversión/deshacer) no se valida: puede
        // estar fuera de las opciones que conoce el catálogo.
        if op != Operacion::Borrar && !explicito {
            for c in &campos {
                if let Some(p) = f.parametro(&c.nombre) {
                    validar(p, &c.despues, c.secreto).map_err(CambioError::Invalida)?;
                }
            }
        }
        if campos.is_empty() && matches!(op, Operacion::Editar | Operacion::Crear) {
            return Err(CambioError::SinCambios);
        }
        if payload.iter().any(|(_, v)| v == MASCARA) {
            return Err(CambioError::Invalida(Motivo::new(VALOR_ENMASCARADO)));
        }
        Ok(Plan {
            funcion: f.clone(),
            operacion: op,
            instancia: req.instancia.clone(),
            valores: efectivos,
            payload,
            campos,
            lectura,
            ids_antes: None,
        })
    }

    /// Ids de las instancias de la lista de `plan` (para saber cuál se crea).
    pub(super) async fn ids_de_la_lista(
        &self,
        plan: &Plan,
    ) -> Result<BTreeSet<String>, hgu::Error> {
        let Some(id_param) = plan.funcion.lista.as_ref().map(|l| l.id_param.as_str()) else {
            return Ok(BTreeSet::new());
        };
        Ok(self
            .listar(&plan.lectura)
            .await?
            .iter()
            .filter_map(|e| buscar(e, id_param).map(str::to_owned))
            .collect())
    }

    /// Valores de la instancia que muestra `l` (vacío si no hay lectura).
    pub(super) async fn leer(&self, l: &Lectura) -> Result<BTreeMap<String, String>, hgu::Error> {
        let c = &self.state.hgu;
        match l {
            Lectura::Xml {
                funcion,
                params,
                buscar,
                ..
            } => {
                let p: Vec<(&str, &str)> = params
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                let n = match buscar {
                    None => c.call(funcion, &p).await?,
                    Some(b) => {
                        let ident = [(b.campo.as_str(), b.valor.as_str())];
                        c.call_por_id(funcion, &p, &b.posicion, &ident).await?
                    }
                };
                let mut leidos = elementos(&n).into_iter().next().unwrap_or_default();
                // Con los nombres del catálogo, los dé como los dé el
                // modelo del router.
                self.state
                    .catalogo
                    .con_nombres_del_catalogo(funcion, &mut leidos);
                Ok(leidos)
            }
            Lectura::Pagina(page) => {
                let mut vars = page_vars(&c.basic_page(page).await?);
                vars.remove("sessionKey");
                Ok(vars)
            }
            // Una lista sin instancia que leer sola: se lista.
            Lectura::Ninguna | Lectura::Cortafuegos => Ok(BTreeMap::new()),
        }
    }

    /// Todas las instancias de la lista (lectura sin el id, con `all=ALL`).
    pub(super) async fn listar(
        &self,
        l: &Lectura,
    ) -> Result<Vec<BTreeMap<String, String>>, hgu::Error> {
        if *l == Lectura::Cortafuegos {
            let filtros = hgu::cortafuegos::leer(&self.state.hgu).await?;
            return Ok(especiales::filas_del_cortafuegos(&filtros)
                .into_iter()
                .map(|(fila, _)| fila)
                .collect());
        }
        let Lectura::Xml {
            funcion,
            params,
            clave_id,
            ..
        } = l
        else {
            return Ok(Vec::new());
        };
        let mut p: Vec<(&str, &str)> = params
            .iter()
            .filter(|(k, _)| Some(k) != clave_id.as_ref())
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        if !p.iter().any(|(k, _)| *k == "all") {
            p.push(("all", "ALL"));
        }
        let n = self.state.hgu.call(funcion, &p).await?;
        Ok(n.children
            .iter()
            .filter(|c| !c.children.is_empty())
            .map(|c| {
                let mut leidos = hojas(c);
                self.state
                    .catalogo
                    .con_nombres_del_catalogo(funcion, &mut leidos);
                leidos
            })
            .collect())
    }

    /// Zona del router en minutos (UTC menos la hora local), de su resumen.
    async fn zona_del_router(&self) -> Result<i64, CambioError> {
        use especiales::hora_local::{RESUMEN, ZONA};
        let n = self
            .state
            .hgu
            .call(RESUMEN, &[])
            .await
            .map_err(|e| CambioError::router(&e))?;
        fn buscar_zona(n: &hgu::xml::XmlNode) -> Option<&str> {
            n.text_of(ZONA)
                .or_else(|| n.children.iter().find_map(buscar_zona))
        }
        buscar_zona(&n)
            .and_then(|z| z.trim().parse().ok())
            .ok_or_else(|| {
                CambioError::Router(
                    Motivo::new(motivo::ROUTER_INESPERADA).tecnico(format!("{RESUMEN}: {ZONA}?")),
                )
            })
    }

    /// Envía la carga del plan (las claves de la UI básica, ofuscadas con
    /// XOR 0x1f como hace la página).
    pub(super) async fn enviar(&self, plan: &Plan) -> Result<(), hgu::Error> {
        let f = &plan.funcion;
        let pagina = f.pagina.as_deref().unwrap_or_default();
        // Borrar una instancia especial es otra escritura (una regla del
        // cortafuegos, la baja de la UI básica con `item=<FID>|<RID>`, y un
        // filtro vacío, con `item=<FID>`, desde su lista).
        if plan.operacion == Operacion::Borrar
            && let Some(e) = Especial::de(f)
        {
            let (funcion, params) =
                e.baja(plan.instancia.as_deref().unwrap_or_default(), &plan.valores);
            let p: Vec<(&str, &str)> = params
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();
            return self
                .state
                .hgu
                .basic_write(hgu::cortafuegos::PAGINA_LISTA, funcion, &p)
                .await
                .map(drop);
        }
        let basica = !f.name.starts_with("cb");
        let m = &self.state.mascara;
        let params: Vec<(String, String)> = plan
            .payload
            .iter()
            .map(|(k, v)| {
                if basica && es_secreto_param(f, m, k) {
                    (k.clone(), mess_userpass(v))
                } else {
                    (k.clone(), v.clone())
                }
            })
            .collect();
        // La carga se planifica con los nombres del catálogo y viaja como
        // la manda la web del modelo del router (`en` y `solo_en`).
        let params = f.carga_para(&self.state.catalogo.modelo(), params);
        let p: Vec<(&str, &str)> = params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let c = &self.state.hgu;
        if basica {
            c.basic_write(pagina, f.cgi(), &p).await.map(drop)
        } else {
            c.write(pagina, f.cgi(), &p).await.map(drop)
        }
    }

    /// ¿Muestra el router el lado `lado` del plan?
    pub(super) async fn comprobar(&self, plan: &Plan, lado: Lado) -> Comprobacion {
        let c = self.comprobar_en_el_router(plan, lado).await;
        // El router puede aplicar una escritura un poco después de
        // responder: lo leído para mostrar hasta ahora quizá sea de antes.
        self.state.lecturas.invalidar();
        c
    }

    async fn comprobar_en_el_router(&self, plan: &Plan, lado: Lado) -> Comprobacion {
        if plan.lectura == Lectura::Cortafuegos {
            return self.comprobar_cortafuegos(plan, lado).await;
        }
        let f = &plan.funcion;
        let no_leido = |e: hgu::Error| Comprobacion::SinLectura(Motivo::de_router(&e));
        match (plan.operacion, &plan.lectura) {
            (Operacion::Accion, _) => Comprobacion::Coincide(None),
            (_, Lectura::Ninguna) => Comprobacion::Limitada,
            (Operacion::Editar, l) => match self.leer(l).await {
                Ok(actual) => match comparar(f, &plan.campos, &actual, lado) {
                    Comprobacion::Coincide(id) => match no_aplicada(f, &actual, lado) {
                        Some(m) => Comprobacion::Difiere(vec![m]),
                        None => Comprobacion::Coincide(id),
                    },
                    c => c,
                },
                Err(e) => no_leido(e),
            },
            (Operacion::Crear, l @ Lectura::Xml { .. }) => {
                let lista = match self.listar(l).await {
                    Ok(v) => v,
                    Err(e) => return no_leido(e),
                };
                let id_param = f.lista.as_ref().map(|l| l.id_param.as_str());
                let id_de = |e: &BTreeMap<String, String>| {
                    id_param.and_then(|p| buscar(e, p)).map(str::to_owned)
                };
                let con_valores = |e: &BTreeMap<String, String>| {
                    comparar(f, &plan.campos, e, Lado::Nuevo) == Comprobacion::Coincide(None)
                };
                // La instancia del cambio: la de id conocido; si no, la que
                // no estaba antes; sin ids de antes, por valores.
                let candidatas: Vec<&BTreeMap<String, String>> =
                    match (&plan.instancia, &plan.ids_antes, id_param) {
                        (Some(id), _, Some(_)) => lista
                            .iter()
                            .filter(|e| id_de(e).as_ref() == Some(id))
                            .collect(),
                        (None, Some(antes), Some(_)) => lista
                            .iter()
                            .filter(|e| id_de(e).is_some_and(|i| !antes.contains(&i)))
                            .collect(),
                        _ => lista.iter().filter(|e| con_valores(e)).collect(),
                    };
                match (lado, candidatas.as_slice()) {
                    (Lado::Nuevo, []) => Comprobacion::Difiere(vec![Motivo::new(NUEVA_NO_APARECE)]),
                    (Lado::Nuevo, [e]) if con_valores(e) => match no_aplicada(f, e, lado) {
                        Some(m) => Comprobacion::Difiere(vec![m]),
                        None => Comprobacion::Coincide(
                            plan.instancia.is_none().then(|| id_de(e)).flatten(),
                        ),
                    },
                    (Lado::Nuevo, [_]) => {
                        Comprobacion::Difiere(vec![Motivo::new(NUEVA_SIN_VALORES)])
                    }
                    (Lado::Nuevo, varias) => {
                        let ids: Vec<String> = varias.iter().filter_map(|e| id_de(e)).collect();
                        Comprobacion::Difiere(vec![
                            Motivo::new(NUEVAS_VARIAS)
                                .con("n", varias.len())
                                .tecnico(ids.join(", ")),
                        ])
                    }
                    (Lado::Anterior, []) => Comprobacion::Coincide(None),
                    (Lado::Anterior, _) => Comprobacion::Difiere(vec![Motivo::new(NUEVA_EXISTE)]),
                }
            }
            (Operacion::Crear, _) => Comprobacion::Limitada,
            (Operacion::Borrar, l) => {
                let existe = match self.leer(l).await {
                    Ok(a) if a.is_empty() => false,
                    Ok(a) => {
                        comparar(f, &plan.campos, &a, Lado::Anterior)
                            == Comprobacion::Coincide(None)
                    }
                    Err(hgu::Error::CallFailed { .. } | hgu::Error::SinInstancia(_)) => false,
                    Err(e) => return no_leido(e),
                };
                match (lado, existe) {
                    (Lado::Nuevo, false) | (Lado::Anterior, true) => Comprobacion::Coincide(None),
                    (Lado::Nuevo, true) => {
                        Comprobacion::Difiere(vec![Motivo::new(SIGUE_EXISTIENDO)])
                    }
                    (Lado::Anterior, false) => {
                        Comprobacion::Difiere(vec![Motivo::new(YA_NO_EXISTE)])
                    }
                }
            }
        }
    }
}

/// Una regla de puertos activada (`adm_state` 1) que el router guarda pero
/// no aplica (`opr_status` distinto de 1: sin interfaz de internet, por
/// ejemplo) no está hecha: el puerto no se abre. Solo al comprobar el lado
/// nuevo y si la lectura trae `opr_status`; el motivo, o `None`.
fn no_aplicada(f: &Funcion, e: &BTreeMap<String, String>, lado: Lado) -> Option<Motivo> {
    if lado != Lado::Nuevo || f.name != "cbSetNatPortMapping" {
        return None;
    }
    let activa = buscar(e, "adm_state").is_some_and(|v| v.trim() == "1");
    let estado = buscar(e, "opr_status")?.trim();
    (activa && estado != "1")
        .then(|| Motivo::new(REGLA_NO_APLICADA).tecnico(format!("opr_status {estado}")))
}

/// Primer elemento de `identidad` que la instancia leída (`actual`) ya no
/// tiene igual (sin espacios ni mayúsculas: una MAC puede llegar de otra
/// forma); `None` si sigue siendo la misma.
pub(super) fn identidad_cambiada<'a>(
    identidad: &'a BTreeMap<String, String>,
    actual: &BTreeMap<String, String>,
) -> Option<&'a str> {
    identidad
        .iter()
        .find(|(k, v)| {
            !actual
                .get(*k)
                .is_some_and(|a| a.trim().eq_ignore_ascii_case(v.trim()))
        })
        .map(|(k, _)| k.as_str())
}

/// Las guardas de escritura de `f`. `exento` salta solo su bloqueo del
/// catálogo (`f.bloqueada`): las demás se comprueban siempre.
pub(super) fn guardas(f: &Funcion, exento: bool) -> Result<&Funcion, CambioError> {
    let nombre = &f.name;
    if let Some(m) = f.bloqueada.as_ref().filter(|_| !exento) {
        return Err(CambioError::Bloqueada(
            Motivo::new(BLOQUEADA_CATALOGO).tecnico(m.clone()),
        ));
    }
    if f.tipo == Tipo::Lectura {
        return Err(CambioError::Invalida(
            Motivo::new(ES_LECTURA).tecnico(nombre.clone()),
        ));
    }
    if f.pagina.is_none() {
        return Err(CambioError::Invalida(
            Motivo::new(SIN_PAGINA).tecnico(nombre.clone()),
        ));
    }
    if CAMBIAN_IP_LAN.contains(&f.name.as_str()) {
        return Err(CambioError::Bloqueada(Motivo::new(BLOQUEO_IP_LAN)));
    }
    let basica = f.origen == catalogo::Origen::Basica || !f.name.starts_with("cb");
    if basica
        && f.parametros
            .iter()
            .any(|p| p.tipo == catalogo::TipoParam::Secret)
    {
        return Err(CambioError::Bloqueada(Motivo::new(BLOQUEO_SECRETOS_BASICA)));
    }
    Ok(f)
}

// Motivos de este módulo (claves i18n).
const FUNCION_DESCONOCIDA: &str = "motivo-funcion-desconocida";
const PARAMETRO_DESCONOCIDO: &str = "motivo-parametro-desconocido";
const NO_SE_BORRA: &str = "motivo-no-se-borra";
const VACIO_NO_ADMITIDO: &str = "motivo-vacio-no-admitido";
const ID_NO_COINCIDE: &str = "motivo-id-no-coincide";
const INSTANCIA_CAMBIADA: &str = "motivo-instancia-cambiada";
const SIN_VALOR_ANTERIOR: &str = "motivo-sin-valor-anterior";
const VALOR_ENMASCARADO: &str = "motivo-valor-enmascarado";
const NUEVA_NO_APARECE: &str = "motivo-nueva-no-aparece";
const NUEVA_SIN_VALORES: &str = "motivo-nueva-sin-valores";
const NUEVAS_VARIAS: &str = "motivo-nuevas-varias";
const NUEVA_EXISTE: &str = "motivo-nueva-existe";
const SIGUE_EXISTIENDO: &str = "motivo-sigue-existiendo";
const YA_NO_EXISTE: &str = "motivo-ya-no-existe";
const REGLA_NO_APLICADA: &str = "motivo-regla-no-aplicada";
/// La función está bloqueada en el catálogo (su motivo, en lo técnico).
pub(crate) const BLOQUEADA_CATALOGO: &str = "motivo-bloqueada-catalogo";
const ES_LECTURA: &str = "motivo-es-lectura";
const SIN_PAGINA: &str = "motivo-sin-pagina";

#[cfg(test)]
mod tests_identidad;
