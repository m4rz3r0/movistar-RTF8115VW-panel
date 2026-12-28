//! Reglas de `comprobar` sobre un catálogo de funciones y unos ajustes
//! sintéticos.

use ajustes::{CatalogoAjustes, claves_requeridas, comprobar, riesgo};
use catalogo::{Catalogo, Riesgo, mask::Mascara};

mod comun;
use comun::*;

mod campos;
mod carga;
mod elementos;
mod lotes;
mod por_id;
mod sensibles;
mod validar;
