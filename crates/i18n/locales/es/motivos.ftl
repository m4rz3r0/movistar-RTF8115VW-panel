# Motivos de los errores del gestor de cambios y del cliente del router
# (crates/panel/src/changes/motivo.rs). Son fragmentos en minúscula: van
# detrás de otro texto («Petición no válida: …») o en el Historial. Las
# claves que acaban en el Historial están guardadas en las bases de datos:
# no se renombran ni se borran.

## Cliente del router
motivo-router-red = no se pudo conectar con el router
motivo-router-credenciales = el router no acepta el usuario o la contraseña
motivo-router-bloqueado = el router tiene bloqueado el inicio de sesión por demasiados intentos fallidos; hay que esperar a que lo levante
motivo-router-otra-sesion = el router ya tiene abierta otra sesión de administración
motivo-router-sesion = la sesión con el router caduca al momento
motivo-router-rechaza = el router rechazó la petición
motivo-router-sin-configurar = todavía no se han guardado la dirección, el usuario y la contraseña del router
motivo-router-inesperada = el router dio una respuesta inesperada
motivo-router-sin-instancia = el router ya no tiene ese elemento

## Errores del gestor sin motivo propio
motivo-sin-cambios = no hay nada que cambiar
motivo-en-curso = hay otro cambio en curso
motivo-cola-llena = ya hay { $max } cambios en cola: espera a que se apliquen o quita alguno
motivo-palabra = la palabra de confirmación no coincide
motivo-token = el cambio preparado ha caducado o ya se usó; revísalo de nuevo
motivo-verificacion = el router no muestra el cambio

## Bloqueos
motivo-bloqueo-ip-lan = cambiar la IP del router cortaría la conexión del propio panel; hazlo desde la web del router
motivo-bloqueo-secretos-basica = falta comprobar con el router real cómo guarda las claves su web básica
motivo-deshacer-solo-tapados = solo cambió una clave que el router no deja leer: no hay valor anterior al que volver

## Valores
motivo-longitud = { $forma ->
    [rango] de { $min } a { $max }
    [minimo] al menos { $min }
    [maximo] como mucho { $max }
    [exactas] { $exactas }
   *[nada] solo
} { $ascii ->
    [si] caracteres ASCII
   *[no] bytes
}{ $hex ->
    [no] {""}
   *[otro] {" "}o { $hex } cifras hexadecimales
}
motivo-valor-longitud = { $campo }: debe tener { motivo-longitud }
motivo-valor-longitud-con-valor = { $campo }: «{ $valor }» no vale: debe tener { motivo-longitud }
motivo-valor-caracteres = { $campo }: contiene caracteres no válidos
motivo-valor-no-valido = { $campo }: «{ $valor }» no es un valor válido
motivo-condicion-vacia = { $campo }: no se puede activar con { $valor } vacío; ningún dispositivo encajaría y el router dejaría de dar IP nueva
motivo-difiere-campo = { $campo }: se esperaba «{ $esperado }» y el router tiene «{ $leido }»

## Planificación y comprobación (changes/router.rs)
motivo-funcion-desconocida = esa función no está en el panel
motivo-parametro-desconocido = la petición lleva un campo que esa función no tiene
motivo-no-se-borra = los elementos de esa función no se pueden borrar así
motivo-vacio-no-admitido = { $campo }: en el { $modelo } no se puede dejar vacío (el router se quedaría con lo que tiene)
motivo-id-no-coincide = el identificador de la petición no coincide con el del elemento
motivo-instancia-cambiada = el elemento { $instancia } ya no es el mismo que al preparar el cambio: no se escribe, para no tocar otro
motivo-sin-valor-anterior = no se puede leer el valor actual de un campo; sin el valor anterior no se podría deshacer
motivo-valor-enmascarado = un valor enmascarado no se puede escribir en el router
motivo-nueva-no-aparece = no aparece el elemento nuevo
motivo-nueva-sin-valores = el elemento nuevo no tiene los valores escritos
motivo-nuevas-varias = aparecen { $n } elementos nuevos y no se sabe cuál es el de este cambio; no se borra nada
motivo-nueva-existe = el elemento nuevo sigue existiendo
motivo-sigue-existiendo = el elemento sigue existiendo
motivo-ya-no-existe = el elemento ya no existe
motivo-regla-no-aplicada = el router guarda la regla, pero no la aplica
motivo-bloqueada-catalogo = esta función no se puede usar para hacer cambios
motivo-es-lectura = esa función solo lee
motivo-sin-pagina = el catálogo no dice desde qué página se escribe esa función

## Valores especiales (hora, DHCP, ranuras)
motivo-hora-no-vale = «{ $valor }» no es una fecha y hora (AAAA-MM-DD HH:MM) ni un número de segundos
motivo-opcion-dhcp-codigo = «{ $valor }» no es un código de opción (de 0 a { $max })
motivo-ranura-solo-editar = las IP reservadas del grupo solo se cambian al editarlo
motivo-ranura-sin-ip = falta la IP de la reserva nueva
motivo-ranura-llena = no queda ningún hueco libre para otra IP reservada ({ $n } usados)
motivo-falta-parametro = a la petición le falta un campo que pide la lectura

## Usuarios del router
motivo-interno = error interno del panel (el detalle está en su registro)
motivo-usuario-contrasena = la contraseña del usuario no es válida
motivo-usuario-nuevo-no-aparece = no aparece el usuario nuevo
motivo-usuario-nuevo-existe = el usuario nuevo sigue existiendo
motivo-usuario-sigue = el usuario sigue existiendo
motivo-usuario-ya-no-existe = el usuario ya no existe

## Cortafuegos
motivo-valor-campo = { $campo }: valor no válido
motivo-regla-no-es-del-panel = la regla ya no es la del panel (no está o tiene otra huella): no se borra, para no tocar otra
motivo-filtro-sin-numero = el filtro de la regla no tiene un identificador numérico: no se borra
motivo-regla-otro-filtro = la regla ya no está en el filtro donde se creó: no se borra, para no tocar otra
motivo-baja-sin-filtro = ya no está el filtro de la regla: la baja borró más de la cuenta
motivo-baja-de-mas = faltan otras reglas del filtro: la baja borró más de la cuenta
motivo-regla-sigue = la regla sigue existiendo
motivo-sin-internet = no se sabe cuál es la conexión a internet
motivo-sin-filtro-internet = el cortafuegos no tiene el filtro de entrada de la conexión a internet
motivo-solo-sin-ping = con esta función solo se escribe la regla «sin ping» del panel
motivo-regla-en-filtro-internet = la regla va en el filtro de entrada de la conexión a internet
motivo-regla-nueva-no-aparece = no aparece la regla nueva
motivo-reglas-nuevas-varias = aparecen { $n } reglas nuevas y no se sabe cuál es la de este cambio; no se borra nada
motivo-regla-nueva-existe = la regla nueva sigue existiendo
motivo-regla-ya-no-existe = la regla ya no existe
motivo-filtro-no-reescribible = el filtro no se puede volver a escribir igual: no se toca
motivo-no-es-del-editor = no es una petición del editor del cortafuegos
motivo-regla-no-esta = la regla ya no está en el router: no se escribe
motivo-filtro-no-esta = el filtro ya no está en el router: no se escribe
motivo-regla-cambiada = la regla ya no es igual en el router: no se escribe
motivo-filtro-cambiado = el filtro ya no es igual en el router: no se escribe
motivo-regla-no-reescribible = la regla no se puede volver a escribir igual: no se toca
motivo-regla-cambia-filtro = una regla no cambia de filtro: bórrala y créala en el otro
motivo-filtro-version = un filtro con reglas no cambia de versión de IP
motivo-filtro-con-reglas = el filtro tiene reglas: solo se borra vacío
motivo-regla-otros-valores = la regla no tiene los valores esperados
motivo-filtro-nuevo-no-aparece = no aparece el filtro nuevo
motivo-filtros-nuevos-varios = aparecen { $n } filtros nuevos y no se sabe cuál es el de este cambio; no se borra nada
motivo-filtro-nuevo-existe = el filtro nuevo sigue existiendo
motivo-filtro-sigue = el filtro sigue existiendo
motivo-filtros-baja-de-mas = faltan otros filtros: la baja borró más de la cuenta
motivo-filtro-otros-valores = el filtro no tiene los valores esperados
motivo-filtro-ya-no-existe = el filtro ya no existe

## Escrituras sin respuesta y deshacer
motivo-sigue-como-antes = el router sigue con los valores de antes: no se aplicó
motivo-otros-valores = el router muestra otros valores
motivo-ya-deshecho = este cambio ya se ha deshecho (cambio { $deshecho_por })
motivo-cambio-no-existe = el cambio no existe
motivo-solo-aplicado = solo se puede deshacer un cambio aplicado
motivo-sin-deshacer = este cambio no se puede deshacer (es una acción o no se conocen los valores anteriores)

## Aplicación y reversión
motivo-creada-desconocida = no se sabe qué elemento se creó; revisa la lista en el router
motivo-reversion-no-verificada = el router no muestra la vuelta atrás
motivo-reversion-rechazada = el router rechazó la vuelta atrás
motivo-sin-pasos = el cambio no tiene pasos
motivo-accion-sola = una acción solo puede ir sola (no se podría revertir si fallara otro paso)
motivo-retomando = el panel aún está retomando cambios pendientes; prueba otra vez
motivo-interrumpida = la aplicación del cambio se interrumpió
motivo-sondeo-ocupado = no se pudo parar a tiempo la lectura del router; no se ha cambiado nada

## Consultas y cola
motivo-no-es-lista = esa función no tiene una lista de elementos
motivo-router-cambiado = paso { $n }: el router ha cambiado desde que se revisó el cambio

## Red del router
motivo-deteccion-descartada = hay un cambio en curso: la red se volverá a detectar después
