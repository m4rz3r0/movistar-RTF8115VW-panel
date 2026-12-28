# Marco, errores comunes, gráficos, tablas y fechas.

## Marco
comun-saltar = Saltar al contenido
comun-marca-inicio = { $marca }, inicio
# La marca mientras el panel no ha leído el modelo del router.
comun-marca-router = Router
comun-nav-principal = Principal
comun-nav-casa = Casa
comun-nav-wifi = Wifi
comun-nav-puertos = Puertos
comun-nav-graficas = Gráficas
comun-nav-ajustes = Ajustes
comun-nav-mejoras = Mejoras
# Solo para lectores de pantalla: el contador de la entrada «Mejoras».
comun-nav-mejoras-pendientes = { $n ->
    [one] 1 paso pendiente
   *[other] { $n } pasos pendientes
}
comun-nav-historial = Historial
comun-nav-biblioteca = Biblioteca
# Solo para lectores de pantalla, tras el nombre de usuario del menú (que
# abre «Ajustes del panel»).
comun-salir = Salir
comun-idioma = Idioma
# Cada idioma, con su propio nombre (igual en todos los ficheros).
comun-idioma-es = Español
comun-idioma-en = English
comun-no-encontrada = Página no encontrada
comun-volver-al-estado = Ir a la portada
comun-cargando = Cargando…

## Errores
comun-error-conexion = No hay conexión con casa. Comprueba la wifi y vuelve a intentarlo.
# Guardada en el Historial (router.ftl): no se renombra ni se borra.
comun-error-interno = Algo ha fallado en el panel
comun-error-interno-id = Algo ha fallado en el panel (código { $id })
comun-error-sesion = La sesión ha caducado. Vuelve a entrar.
comun-error-idioma = No se ha podido cambiar el idioma. Prueba otra vez.

## Valores
comun-si = Sí
comun-no = No
comun-valor-oculto = (valor oculto)
secreto-ver = Mostrar «{ $campo }»
secreto-ocultar = Ocultar «{ $campo }»
secreto-sin-leer = El router no deja leerla
comun-sin-valor = sin valor
comun-sin-datos = Sin datos
comun-sin-datos-min = sin datos
comun-conectado = Conectado
comun-conectado-min = conectado
comun-sin-conexion = Sin conexión
comun-sin-conexion-min = sin conexión
comun-ahora = ahora
comun-en-curso = en curso

## Gráficos
comun-col-hora = Hora
comun-col-inicio = Inicio
comun-col-fin = Fin
comun-col-duracion = Duración
comun-col-causa = Causa
comun-causa-sin-internet = No había internet
comun-causa-sin-respuesta = El router no respondía
comun-causa-sin-respuesta-min = el router no respondía
comun-causa-reinicio = El router se reinició a { LAS($hora) }
comun-causa-reinicio-min = el router se reinició a { LAS($hora) }
comun-sin-datos-intervalo = Sin datos en este intervalo
comun-ver-datos-tabla = Ver los datos en una tabla
comun-ver-cortes-tabla = Ver los cortes en una tabla
comun-sin-cortes = Sin cortes
comun-sin-cortes-intervalo = Sin cortes en este intervalo
comun-cortes = { $n ->
    [one] { $n } corte
   *[other] { $n } cortes
}
comun-disponible = { $disponible } disponible
comun-disponible-caido = { $disponible } disponible · { $caido } sin conexión
comun-franja-aria = Disponibilidad de internet: { $disponible }, { $cortes ->
        [one] { $cortes } corte
       *[other] { $cortes } cortes
    }, { $caido } sin conexión
comun-serie-resumen = { $serie }: última { $ultima }, máxima { $maxima }
comun-serie-sin-datos = { $serie }: sin datos

## Fechas: día y mes ($dia y $mes con dos cifras; $n_dia y $n_mes, números)
comun-fecha-dia-mes = { $dia }/{ $mes }
comun-fecha-dia-mes-anio = { $dia }/{ $mes }/{ $anio }
