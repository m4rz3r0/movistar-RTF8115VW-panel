//! Interruptores de la validación real en el gestor: qué funciones
//! pendientes de validar en el router real deja hacer este proceso.
//!
//! Son los valores de la versión ([`crate::validacion_real::en_la_version`]).
//! Las pruebas contra router-sim recorren los caminos felices de las
//! funciones que la versión desactiva: las habilitan con
//! [`crate::config::Config::habilitar_todo`], el mismo interruptor que da
//! por comprobadas las escrituras del catálogo, y que solo atiende un
//! binario de depuración.

use super::ChangeManager;
use crate::validacion_real::{Desactivadas, Funcion3};

impl ChangeManager {
    /// Las funciones de la validación real que este gestor tiene
    /// desactivadas: lo que manda el servidor a la interfaz y lo que
    /// comprueba antes de escribir.
    pub fn desactivadas(&self) -> Desactivadas {
        if self.todo_habilitado {
            Desactivadas::ninguna()
        } else {
            Desactivadas::de_la_version()
        }
    }

    /// Clave del motivo por el que `f` está desactivada, o `None`.
    pub(crate) fn sin_validar(&self, f: Funcion3) -> Option<&'static str> {
        self.desactivadas().motivo(f)
    }
}
