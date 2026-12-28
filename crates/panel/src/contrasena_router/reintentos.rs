//! Cuándo se vuelve a probar la contraseña nueva del router si aún no
//! entra: pocos intentos con espera creciente.

use std::time::Duration;

/// Primera espera antes de reintentar; cada una dobla la anterior.
const PRIMERA: Duration = Duration::from_secs(1);
/// Lo más que se reintenta. Con la primera prueba son 3 inicios fallidos: el
/// RTF8316VW bloquea el inicio de sesión a los 8, y así caben dos cambios.
const MAX_INTENTOS: usize = 2;

/// Las esperas antes de cada reintento dentro de `plazo`: 1, 2, 4… s, la
/// última hasta acabar justo en el plazo, y como mucho [`MAX_INTENTOS`].
/// Con el plazo de serie (10 s), a 1 y 10 s.
pub(crate) fn pausas(plazo: Duration) -> Vec<Duration> {
    let mut out = Vec::new();
    let (mut usado, mut siguiente) = (Duration::ZERO, PRIMERA);
    while usado < plazo && out.len() < MAX_INTENTOS {
        let p = if out.len() + 1 == MAX_INTENTOS {
            plazo - usado
        } else {
            siguiente.min(plazo - usado)
        };
        out.push(p);
        usado += p;
        siguiente *= 2;
    }
    out
}
