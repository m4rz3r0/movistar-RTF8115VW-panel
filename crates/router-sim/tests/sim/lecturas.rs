//! Lecturas: cada ajuste del catálogo se lee en el simulador.

use super::*;

/// Cada ajuste del catálogo se lee en el sim con su lectura y sus
/// parámetros (o buscando su instancia por id, si su lectura lo pide), y la
/// respuesta trae el elemento de cada campo (salvo en una lista vacía, como
/// la de DNS dinámico de las fixtures).
#[tokio::test]
async fn cada_ajuste_del_catalogo_se_lee() {
    let sim = start().await;
    let c = client(&sim, Duration::from_secs(5));
    let catalogo = ajustes::CatalogoAjustes::load().unwrap();
    let mut fallos = Vec::new();
    for a in catalogo.todos() {
        let params: Vec<(&str, &str)> = a
            .leer
            .params
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        // El cortafuegos se lee de su página (`var filter`), como lo lee el
        // panel.
        let leida = if a.leer.funcion == hgu::cortafuegos::PAGINA_LISTA {
            hgu::cortafuegos::leer(&c)
                .await
                .map(|f| hgu::cortafuegos::a_xml(&f))
        } else {
            match a.busqueda() {
                Some((posicion, ident)) => {
                    c.call_por_id(&a.leer.funcion, &params, posicion, &ident)
                        .await
                }
                None => c.call(&a.leer.funcion, &params).await,
            }
        };
        let n = match leida {
            Ok(n) => n,
            Err(e) => {
                fallos.push(format!("{}: {e}", a.id));
                continue;
            }
        };
        let vacia = a.lista && n.children.iter().all(|h| h.tag == "Result");
        if vacia {
            continue;
        }
        for campo in &a.campos {
            let elementos =
                std::iter::once(&campo.lee).chain(campo.ademas.iter().map(|ad| &ad.lee));
            for lee in elementos {
                if valor(&n, lee).is_none() {
                    fallos.push(format!("{}.{}: falta {lee}", a.id, campo.id));
                }
            }
        }
    }
    assert!(fallos.is_empty(), "{fallos:#?}");
}
