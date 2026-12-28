# Historial de cambios y secretos revelados.
historial-titulo = Historial
historial-vacio = Todavía no hay cambios
historial-vacio-sub = Aquí aparecerán los cambios que hagas desde el panel y las contraseñas que hayas mostrado.
historial-pagina-vacia = No hay entradas en esta página.
historial-volver-recientes = Volver a las más recientes
historial-paginas = Páginas del historial
historial-mas-recientes = ← Más recientes
historial-mas-antiguos = Más antiguos →
historial-pagina-de = Página { $pagina } de { $paginas } · { $total ->
    [one] { $total } entrada
   *[other] { $total } entradas
}
historial-sin-campos = Sin campos
historial-campos = { $n ->
    [one] { $n } campo
   *[other] { $n } campos
}: { $nombres }
historial-instancia-sep = { " · " }instancia { $i }
historial-instancia-par = { " " }(instancia { $i })
historial-revelado-de = de
historial-revelado-campo = Se mostró «{ $campo }»
historial-revelado-clave = Se mostró una clave
historial-tecnico = Detalles técnicos
historial-cambio-router = Cambio en el router
historial-clave-sin-leer = (el router no deja leerla)
historial-valor-anterior = { $campo }, valor anterior
historial-valor-nuevo = { $campo }, valor nuevo
historial-secreto = Secreto
historial-creado = Creado
historial-ultimo-estado = Último cambio de estado
historial-deshecho-por = Deshecho por
historial-deshace-a = Deshace a
historial-deshacer = Deshacer
historial-deshacer-lector = { " " }el cambio nº { $id }
historial-error-deshacer = No se puede deshacer: { $motivo }.
historial-pasos = { " · " }{ $n ->
    [one] { $n } paso
   *[other] { $n } pasos
}
historial-pasos-lista = Pasos del cambio
historial-paso-num = Paso { $n }
historial-paso-pendiente = sin aplicar
historial-paso-omitido = omitido
historial-paso-aplicando = aplicando
historial-paso-aplicado = aplicado
historial-paso-fallido = fallido
historial-paso-revertido = revertido
historial-paso-cancelado = cancelado
# Notas y errores del gestor de cambios: se guardan como claves en la base
# de datos de cada instalación y se pintan en el idioma de quien mira el
# Historial. No se renombran ni se borran (solo se cambia su texto).
nota-paso = paso { $n }: { $nota }
nota-paso-nombre = paso { $n } ({ $nombre }): { $nota }
nota-desconocida = algo no salió como se esperaba (más en «Detalles técnicos»)
nota-verificacion-limitada = no se ha podido comprobar del todo: el router no muestra lo que se escribió
nota-reinicio-sin-respuesta = el router no respondió a la orden de reinicio
nota-sin-confirmar = el router no confirmó el cambio
nota-releido-aplicada = al volver a leerlo, ya estaba aplicado
nota-sin-campos-escritos = el router no muestra lo que se escribió
nota-sin-releer = tampoco se pudo volver a leer
nota-wan-caida = la conexión a internet ya estaba caída antes del cambio: solo se vigila que el router responda
nota-retomada = vigilancia retomada tras un reinicio del panel
nota-sin-vigilancia = aplicado sin vigilancia: no afecta a la conexión del panel con el router
nota-vigilancia-terminada = { $usuario } dio la vigilancia por terminada antes de tiempo
nota-cola-anterior-deshecho = no se aplicó porque el cambio anterior se deshizo
nota-cola-anterior-no-aplicado = no se aplicó porque el cambio anterior no llegó a aplicarse
nota-cola-router-cambiado = no se aplicó: el router ha cambiado desde que lo revisaste; vuelve a prepararlo
nota-cola-no-preparado = no se aplicó: al llegarle el turno no se pudo preparar
nota-cola-quitado = { $usuario } lo quitó de la cola
nota-cola-interrumpida = no se aplicó: el panel se detuvo o se reinició antes de llegarle el turno
cambio-error-router = el router no hizo el cambio
cambio-error-verificacion = el router no muestra los valores escritos
cambio-error-preparar = no se pudo preparar el paso
cambio-error-revertido = se volvió a los valores anteriores
cambio-error-sin-revertir = no se pudo volver a los valores anteriores
cambio-error-sin-inversa = no se puede volver atrás: no se conocen los valores anteriores
cambio-error-router-no-responde = el router dejó de responder
vigilancia-terminar = Todo bien, terminar
vigilancia-terminando = Terminando…
cola-quitar = Quitar de la cola
cola-quitando = Quitando…
cambio-terminar-no-vigila = Ese cambio ya no se está vigilando.
cambio-terminar-otro-usuario = Solo quien hizo el cambio puede terminar su vigilancia.
cambio-terminar-fallando = El router no respondió bien en la última comprobación: espera a que se recupere o a que el cambio se deshaga solo.
cambio-quitar-no-en-cola = Ese cambio ya no está esperando en la cola.
cambio-quitar-otro-usuario = Solo quien lo puso en la cola puede quitarlo.
cambio-error-internet-caida = se cayó la conexión a internet
cambio-error-reinicio-sin-vuelta = el router no volvió a responder en los { $s } s siguientes al reinicio
cambio-error-accion = una acción no se puede deshacer
cambio-error-interrumpido = interrumpido por un reinicio del panel antes de terminar
cambio-error-ningun-paso = no quedó ningún paso aplicado
cambio-error-sin-pasos = interrumpido: el cambio no tiene pasos
cambio-error-no-aplicado = interrumpido: el cambio no quedó aplicado
cambio-error-reinicio-incierto = interrumpido: no se sabe si el router llegó a reiniciarse
cambio-error-sin-respuesta-tras-panel = el router no responde tras reiniciar el panel
cambio-error-sin-comprobar = interrumpido: no se puede comprobar cómo quedó el router
cambio-error-antes-de-aplicar = interrumpido antes de aplicar: el router tiene los valores anteriores
cambio-error-sin-cambio = interrumpido: el router no muestra el cambio
cambio-error-paso-ilegible = no se puede leer el paso guardado

## Cambios de cuando el panel gestionaba las cuentas de la web del router
# Ya no lo hace, pero el Historial guarda estas claves (y las `motivo-usuario-*`):
# no se renombran ni se borran.
ajuste-seguridad-usuarios_router-titulo = Cuentas de la web del router
usuarios-router-error-protegido = Este usuario está protegido: es el que usa el panel para entrar en el router o la cuenta del operador. No se puede borrar ni cambiar desde aquí.
usuarios-router-error-existe = Ya hay un usuario con ese nombre en el router.
usuarios-router-error-nombre = El nombre tiene que tener de 4 a 20 letras sin tilde, números o «_», sin espacios.
usuarios-router-error-no-existe = Ese usuario ya no está en el router: vuelve a leer la lista.
usuarios-router-error-en-curso = Hay otro cambio en curso en el router: espera a que termine.
usuarios-router-error-rechazado = El router no aceptó el cambio: el usuario sigue como estaba.
usuarios-router-error-no-entra = El router respondió, pero el usuario no entra con la contraseña nueva. Prueba otra vez o cámbiala desde la web del router.
usuarios-router-error-grupo = El usuario ya entra con la contraseña nueva, pero el router no muestra el tipo de cuenta pedido. Vuelve a leer la lista.
usuarios-router-historial-nota = La contraseña nueva no se guarda en el panel: este cambio no se puede deshacer desde aquí.
usuarios-router-error-uno-cada-vez = Los usuarios se borran de uno en uno.
usuarios-router-error-nombre-baja = Ese nombre no se puede borrar desde el panel: lleva «:» o caracteres de control.
usuarios-router-error-grupo-sistema = Ese tipo de cuenta es el del operador: elige Administrador o Usuario.
usuarios-router-error-grupo-no-valido = Elige un tipo de cuenta: Administrador o Usuario.
usuarios-router-nota-revertido = Se volvió a crear el usuario borrado con una contraseña nueva que el panel no guarda. En este router esa cuenta no puede entrar en la web; si necesitas otra contraseña, bórrala y créala de nuevo.
