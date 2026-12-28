# Página de Ajustes del router: textos comunes a todos los temas, errores al
# leer o escribir un valor, niveles y riesgos. Los textos de cada ajuste
# están en `ajustes-<tema>.ftl`.

## Página
ajustes-detalles-tecnicos = Detalles técnicos
ajustes-detalles-tecnicos-desc = Para quien quiera saber qué funciones del router se usan por debajo.
ajustes-detalles-lectura = Lectura
ajustes-detalles-escrituras = Escrituras
ajustes-detalles-parametros = Parámetros
ajustes-solo-lectura = Ahora solo se pueden consultar los ajustes: el router (su modelo o su firmware) no está probado con el panel. Si es otro firmware de un modelo probado, puedes confirmarlo en Ajustes → Conexión con el router.
ajustes-valor-desconocido = Valor no reconocido ({ $valor })
ajustes-valor-desconocido-desc = El router tiene puesto un valor que no está entre las opciones. Se conserva tal cual mientras no elijas otro.
ajustes-efecto = Al aplicarlo
ajustes-actualizando = Actualizando…
ajustes-volver = Ir a los ajustes de Internet
ajustes-solo-lectura-aviso = Ahora solo se pueden consultar los ajustes: el router (su modelo o su firmware) aún no está probado con el panel.
ajustes-solo-lectura-enlace = Ver en Conexión con el router
ajustes-modelo-parcial = Con el { $modelo }, el panel de momento solo cambia lo que ya se ha comprobado en ese modelo ({ $comprobadas } de { $total } clases de cambios). Lo demás se ve, pero aún no se puede cambiar desde aquí.
ajustes-que-hace = ¿Qué hace esto?
ajustes-guardar = Guardar
ajustes-cancelar = Cancelar
ajustes-recomendado-valor = Recomendado: { $valor }
ajustes-recomendado-pros = A favor y en contra
ajustes-recomendado-marca = A favor:
ajustes-recomendado-contra-marca = En contra:
ajustes-recomendado-favor = A favor
ajustes-recomendado-contra = En contra
ajustes-secreto-tapado-pedir = El router no deja leer esta clave: escríbela para guardar los cambios.
ajustes-secreto-sin-leer-desc = El router no deja leer el valor que tiene; si escribes uno, se guarda el nuevo.
ajustes-hueco = Este ajuste tendrá aquí su propia pantalla; todavía no está lista.
ajustes-lista-vacia = No hay ninguno configurado.
ajustes-lista-filtrar = Filtrar la lista
ajustes-lista-ninguna = Nada coincide con «{ $texto }».
ajustes-lista-nombre = Nombre
ajustes-lista-estado = Estado
ajustes-lista-borrar = Borrar
ajustes-lista-sin-editar = Por ahora esta lista solo se puede consultar.

## Temas
ajustes-tema-internet = Internet
ajustes-tema-internet-desc = Cómo sale tu casa a internet y qué servidores de nombres usa.
ajustes-tema-wifi = Wifi
ajustes-tema-wifi-desc = Tus redes inalámbricas: nombre, contraseña, seguridad y radios.
ajustes-tema-red_local = Red local
ajustes-tema-red_local-desc = Los dispositivos de casa, sus direcciones y las IP fijas.
ajustes-tema-puertos = Puertos
ajustes-tema-puertos-desc = Qué puede llegar desde internet a los dispositivos de tu casa.
ajustes-tema-seguridad = Seguridad
ajustes-tema-seguridad-desc = Quién puede entrar al router y la gestión remota del operador.
ajustes-tema-telefono = Teléfono
ajustes-tema-telefono-desc = La línea de teléfono fijo del router.
ajustes-tema-sistema = Sistema
ajustes-tema-sistema-desc = La hora del router y la copia del tráfico para diagnóstico.

## Niveles
ajustes-nivel-avanzado = Avanzado
ajustes-nivel-oculto = Oculto
ajustes-nivel-oculto-desc = No aparece en la web del operador.

## Riesgos
ajustes-riesgo-bajo = Riesgo bajo
ajustes-riesgo-bajo-desc = No corta la conexión.
ajustes-riesgo-medio = Riesgo medio
ajustes-riesgo-medio-desc = Puede cortar un momento la wifi o algún servicio.
ajustes-riesgo-alto = Riesgo alto
ajustes-riesgo-alto-desc = Puede dejarte sin internet o sin acceso al router.

## Errores
ajustes-error-tema = Ese tema de ajustes no existe.
ajustes-error-lectura = No se ha podido leer este ajuste del router. Prueba otra vez en un momento.
ajustes-error-sin-instancia = El router no tiene la parte de su configuración que lee este ajuste: no se muestra ni se cambia.
ajustes-error-vacio = Este campo no puede quedar vacío.
ajustes-error-corto = Demasiado corto: tiene que ocupar al menos lo que { $min } letras sin tilde. Cada letra con tilde o eñe ocupa como dos, el «€» como tres y un emoji como cuatro.
ajustes-error-largo = Demasiado largo: cabe lo que { $max } letras sin tilde. Cada letra con tilde o eñe ocupa como dos, el «€» como tres y un emoji como cuatro.
ajustes-error-fuera-de-rango = Tiene que ser un número entre { $min } y { $max }.
ajustes-error-fuera-de-rango-desde = Tiene que ser un número igual o mayor que { $min }.
ajustes-error-fuera-de-rango-hasta = Tiene que ser un número igual o menor que { $max }.
ajustes-error-numero = Tiene que ser un número entero, sin decimales.
ajustes-error-ip = No es una dirección IP válida (cuatro números del 0 al 255 separados por puntos).
ajustes-error-mac = No es una dirección MAC válida (seis pares de cifras y letras separados por dos puntos).
ajustes-error-opcion = Elige una de las opciones.
ajustes-error-control = Lleva caracteres que no se pueden escribir, como saltos de línea.
ajustes-error-ascii = Solo admite letras sin tilde ni eñe, cifras y signos corrientes.
ajustes-error-solo-lectura = Este valor solo se puede consultar.
ajustes-error-sin-cambios = Ya está así: el router tiene esos valores y no hay nada que cambiar.
ajustes-error-bloqueada = Todavía no se puede cambiar este ajuste con seguridad desde aquí.
ajustes-error-router = El router no ha podido hacer el cambio. Prueba otra vez en un momento.
ajustes-error-invalida = El panel no ha podido preparar este cambio. Recarga la página y prueba otra vez.
ajustes-error-instancia-cambiada = Algo de lo que ibas a cambiar ya no es igual en el router (quizá su lista ha cambiado de orden): no se ha tocado nada. Vuelve a leer y prueba otra vez.
ajustes-error-ajuste = Ese ajuste no existe.
ajustes-error-campo = Ese ajuste no tiene ese dato. Recarga la página y prueba otra vez.
cambio-error-secreto-tapado = No se puede guardar sin escribir también la clave: el router no la deja leer y, si no se escribe, podría borrarse.
cambio-sin-deshacer-tapado = Este cambio no se puede deshacer: el router no deja leer el valor anterior de «{ $campos }». Si hace falta, escríbelo otra vez en Ajustes.
cambio-aviso-tapado = «{ $campos }» se queda como se escribió: el router no deja leer el valor anterior.
ajustes-error-cambio = Ese cambio no se hizo desde Ajustes. Puedes deshacerlo desde el Historial.
ajustes-error-no-deshacer = Ese cambio ya no se puede deshacer: solo se deshace un cambio ya aplicado (cuando termina la vigilancia) que no se haya deshecho antes.
ajustes-error-requiere = Hace falta elegirlo para «{ $campo }».
ajustes-error-vacio-modelo = en el { $modelo } no se puede dejar vacío. Pon otro valor o déjalo como está.

## Guardar un ajuste: resumen y confirmación
ajustes-grupo-revisar = Revisa el cambio
ajustes-grupo-deshacer-titulo = Volver a como estaba
ajustes-grupo-intro = Esto es lo que va a cambiar en el router.
ajustes-grupo-ajuste-detalle = { $ajuste }: { $detalle }
ajustes-grupo-paso = Paso { $n }
ajustes-grupo-pasos-desc = Desmarca un paso si no quieres aplicarlo ahora.
ajustes-grupo-ya-esta = Ya está así
ajustes-grupo-ya-esta-desc = El router ya tiene estos valores: este paso no hace falta.
ajustes-grupo-col-dato = Dato
ajustes-grupo-col-antes = Ahora
ajustes-grupo-col-despues = Después
ajustes-grupo-vacio = (vacío)
ajustes-grupo-vigilancia = Tras aplicarlo, el panel vigila el router durante { $plazo } y lo deshace solo si deja de responder o se cae internet.
ajustes-grupo-sin-vigilancia = No afecta a la conexión del panel con el router: queda aplicado en cuanto el router lo muestra, sin esperar. Puedes deshacerlo después.
ajustes-grupo-ninguno = Marca al menos un paso para aplicar el cambio.
ajustes-grupo-aplicar = Aplicar
ajustes-grupo-borrar = Borrar
ajustes-grupo-aplicando = Aplicando…
ajustes-grupo-cancelar = Cancelar
ajustes-grupo-cerrar = Cerrar
ajustes-grupo-deshacer = Deshacer
ajustes-grupo-preparando = Preparando…
ajustes-grupo-estado-aplicando = Aplicando el cambio y comprobando que el router lo tiene…
ajustes-grupo-estado-vigilando = Aplicado. Vigilando el router: quedan { $resto }.
ajustes-grupo-estado-aplicado = Hecho: el router tiene ya el cambio.
ajustes-grupo-estado-revertido = El router dejó de responder bien y el cambio se ha deshecho solo.
ajustes-grupo-estado-fallido = No se ha podido aplicar el cambio. El router sigue como estaba.
ajustes-grupo-estado-parcial = No se ha podido aplicar el cambio y una parte no ha vuelto a como estaba. Revísalo en el Historial.
ajustes-grupo-estado-en-cola = En cola (puesto { $puesto }): se aplicará cuando el cambio anterior quede aplicado.
ajustes-grupo-estado-cancelado = No se ha aplicado: el cambio anterior no quedó aplicado o se quitó de la cola. El motivo está en el Historial.

## Cómo estaba al instalar (foto de partida)
ajustes-foto-titulo = Cómo estaba al instalar
ajustes-foto-desc = Lo que ha cambiado en el router desde que instalaste el panel. Si algo no te convence, puedes volver al valor de entonces.
ajustes-foto-tomada = Comparado con cómo estaba el router el { $fecha }.
ajustes-foto-sin-foto = No hay con qué comparar: este panel se instaló antes de que el asistente guardara cómo estaba el router. Lo que cambies desde el panel queda en el Historial.
ajustes-foto-sin-diferencias = Todo está como al instalar el panel.
ajustes-foto-ir-historial = Ver el Historial
ajustes-foto-ir-ajustes = Volver a los ajustes
ajustes-foto-ver-tema = Ver en { $tema }
ajustes-foto-al-instalar = Al instalar
ajustes-foto-ahora = Ahora
ajustes-foto-volver = Volver a este valor
ajustes-foto-alta = Añadido después de instalar
ajustes-foto-baja = Estaba al instalar y ya no está
ajustes-foto-lista-nota = Los cambios en las listas solo se muestran aquí: para deshacerlos, ve a su tema.
ajustes-foto-sin-dato = No se guardó cómo estaban
ajustes-foto-sin-dato-desc = Al instalar el panel no se guardó cómo estaban estos ajustes, así que no se pueden comparar. Es normal si el panel se instaló con una versión anterior, que guardaba menos; no afecta al router ni a tus cambios.
ajustes-foto-sin-leer = Ahora no se han podido leer del router estos ajustes; prueba otra vez en un momento:
ajustes-foto-error-leer = No se ha podido leer la foto de cómo estaba el router. Prueba otra vez en un momento.
ajustes-foto-error-cifrado = No se puede leer cómo estaba el router al instalar: el panel ya no tiene la clave con la que lo guardó. Pasa si se ha cambiado la clave de cifrado del panel.
ajustes-foto-error-sin-foto = No hay foto de cómo estaba el router al instalar el panel.
ajustes-foto-error-sin-dato = De este ajuste no se guardó cómo estaba al instalar.
ajustes-foto-error-lista = Las listas no se pueden volver a como estaban desde aquí: cámbialas en su tema.
ajustes-foto-error-desconocido = Al instalar, el router tenía aquí un valor que el panel no reconoce, así que no puede volver a ponerlo.
ajustes-foto-error-secreto = Al instalar, el router no dejaba leer esta clave, así que el panel no puede volver a ponerla.

## Si cada red emite: insignia de la tarjeta de una red y nota de la de una radio
ajustes-wifi-red-encendida = Encendida
ajustes-wifi-red-apagada = Apagada
ajustes-wifi-red-sin-radio = No emite: la radio está apagada
ajustes-wifi-radio-sin-redes = La radio está encendida, pero ninguna de sus redes emite: en esta banda no hay wifi.
ajustes-wifi-red-no-emite = Encendida, pero no emite
ajustes-wifi-radio-ocultas = { $n ->
    [one] La radio emite una red que el panel no muestra.
   *[other] La radio emite { $n } redes que el panel no muestra.
}
ajustes-wifi-radio-apagada = Apagada
ajustes-wifi-radio-sin-redes-corto = Encendida, sin redes
ajustes-wifi-radio-redes-sin-leer-corto = Encendida, redes sin leer
ajustes-wifi-radio-redes-sin-leer = La radio está encendida, pero alguna de sus redes no se ha podido leer: no se sabe si emite alguna.

## Elementos de cada pestaña: estado, papel, datos, recomendación y acciones
ajustes-estado-sin-leer = Sin leer
ajustes-estado-desconocido = Sin datos
ajustes-papel-principal = Principal
ajustes-papel-invitados = Invitados
ajustes-papel-radio = Radio
ajustes-dato-canal_y_ancho = Canal y ancho
ajustes-dato-canal-auto = Canal automático
ajustes-dato-canal-numero = Canal { $canal }
ajustes-dato-canal-y-ancho = { $canal } · { $ancho } MHz
ajustes-dato-conectados = Dispositivos conectados
ajustes-recomendacion-aplicar = Aplicar lo recomendado
ajustes-accion-encender = Encender
ajustes-accion-apagar = Apagar
ajustes-accion-quitar_wps = Quitar el WPS
ajustes-accion-ocultar_nombre = Ocultar el nombre
ajustes-accion-mostrar_nombre = Mostrar el nombre
ajustes-accion-aislar = Aislar los dispositivos
ajuste-accion-encender-titulo = Redes wifi, encender
ajuste-accion-apagar-titulo = Redes wifi, apagar
ajuste-accion-quitar_wps-titulo = Redes wifi, quitar el WPS
ajuste-accion-ocultar_nombre-titulo = Redes wifi, ocultar el nombre
ajuste-accion-mostrar_nombre-titulo = Redes wifi, mostrar el nombre
ajuste-accion-aislar-titulo = Redes wifi, aislar los dispositivos
ajustes-accion-activar_regla = Activar
ajustes-accion-desactivar_regla = Desactivar
ajustes-accion-borrar_regla = Borrar
ajuste-accion-activar_regla-titulo = Puertos abiertos, activar reglas
ajuste-accion-desactivar_regla-titulo = Puertos abiertos, desactivar reglas
ajuste-accion-borrar_regla-titulo = Puertos abiertos, borrar reglas
ajustes-accion-activar_reserva = Activar
ajustes-accion-desactivar_reserva = Desactivar
ajustes-accion-borrar_reserva = Borrar
ajuste-accion-activar_reserva-titulo = IP fijas, activar
ajuste-accion-desactivar_reserva-titulo = IP fijas, desactivar
ajuste-accion-borrar_reserva-titulo = IP fijas, borrar
ajustes-accion-demasiados = Como mucho { $max } a la vez: desmarca alguno.
ajustes-accion-no-aplica = Esa acción no se puede aplicar a todo lo marcado.
ajustes-accion-ya-estaba = Todas las marcadas ya estaban así: no hay nada que cambiar.
ajustes-accion-tapado = Esta acción no vale para «{ $ajuste }»: guardarlo exige escribir una clave que el router no deja leer. Cámbialo desde su detalle.
ajustes-recomendacion-ahora = Ahora: { $campo }, { $valor }.
ajustes-recomendacion-ahora-si = Ahora: { $campo }.
ajustes-recomendacion-ahora-no = Ahora no: { $campo }.
ajustes-problema-wifi-wps-true = El WPS está activado: quien llegue al router puede conectarse pulsando su botón, sin la contraseña.
ajustes-problema-wifi-activa-false = La red está apagada: ningún dispositivo puede conectarse a ella.
ajustes-problema-wifi-activa-true = La red está encendida: si ahora no tienes visitas, es una red más que se ve desde fuera.
ajustes-problema-wifi-aislamiento-false = Los dispositivos de esta red pueden verse entre ellos: una visita podría curiosear en el dispositivo de otra.
ajustes-problema-wifi-aislamiento-true = Los dispositivos de esta red no se ven entre ellos: no podrás, por ejemplo, enviar contenido a la tele.
ajustes-problema-wifi-visible-false = El nombre de la red está oculto: hay que escribirlo a mano para conectarse.
ajustes-problema-wifi-seguridad-abierta = La red está abierta: cualquiera que esté cerca puede conectarse sin contraseña.
ajustes-leido-hace = { $s ->
    [0] Leído ahora mismo
    [one] Leído hace 1 s
   *[other] Leído hace { $s } s
}
ajustes-leido-hace-min = Leído hace { $min } min
ajustes-elemento-no-existe = No hay nada que se llame «{ $id }» en esta pestaña. Elige una de sus tarjetas.

## Rejilla de elementos: marca, barra, tarjeta, detalle y aviso del cambio
ajustes-marcar = Marcar { $nombre }
ajustes-barra = Acciones para lo marcado
ajustes-marcadas = { $n ->
    [one] 1 marcada
   *[other] { $n } marcadas
}
ajustes-desmarcar-todo = Desmarcar todo
ajustes-barra-sin-leer = No entra lo que no se ha podido leer: { $nombres }.
ajustes-barra-ninguna = Ninguna acción vale para todo lo marcado.
ajustes-tabla-region = Tabla: { $nombre }
ajustes-insignia-aplicando = Aplicando…
ajustes-insignia-comprobando = Comprobando…
ajustes-insignia-en-cola = En cola
ajustes-aviso-comprobando = Ya está en el router; comprobando que todo sigue bien (quedan { $resto }).
ajustes-usuario-en-curso-nuevo = Se está creando: la lista lo confirma al terminar la comprobación.
ajustes-interruptor-si = { $nombre } encendida
ajustes-interruptor-no = { $nombre } apagada
ajustes-abrir = Abrir
ajustes-abrir-nombre = Abrir { $nombre }
ajustes-volver-a-leer = Volver a leer
ajustes-detalle-cerrar = Cerrar el detalle
ajustes-detalle-volver = ‹ { $tema }
ajustes-detalle-basico = Lo esencial
ajustes-descartar = Descartar
ajustes-guardar-cambios = Guardar cambios
ajustes-sin-guardar-titulo = Tienes cambios sin guardar
ajustes-sin-guardar-texto = Si sigues, se pierden los cambios de «{ $nombre }».
ajustes-sin-guardar-seguir = Seguir editando
ajustes-sin-guardar-descartar = Descartar los cambios
ajustes-aviso-cambio = { $titulo }: { $campo }, { $antes } → { $despues }
ajustes-aviso-varios = { $titulo }: { $n ->
    [one] un cambio
   *[other] { $n } cambios
}
ajustes-aviso-cerrar = Cerrar el aviso
ajustes-aviso-conectados = { $n ->
    [one] El dispositivo conectado se queda sin wifi.
   *[other] Los { $n } dispositivos conectados se quedan sin wifi.
}

## Franja de resumen de la wifi

## Internet, Seguridad, Teléfono y Sistema en rejilla: estados de las tarjetas
ajustes-estado-como-se-recomienda = Como se recomienda
ajustes-estado-con-recomendacion = Con una recomendación
ajustes-estado-dns-si = Activado
ajustes-estado-dns-no = Desactivado
ajustes-estado-ddns-si = Activo
ajustes-estado-ddns-no = Desactivado
ajustes-estado-ddns-sin-usar = Sin usar
ajustes-estado-conexion-pppoe = Conectada (PPPoE)
ajustes-estado-conexion-dhcp = Conectada (DHCP)
ajustes-estado-conexion-fija = Conectada (dirección fija)
ajustes-estado-conexion-otro = Conectada
ajustes-estado-conexion-sin = Sin conexión
ajustes-estado-gestion-remota-si = Encendida
ajustes-estado-gestion-remota-no = Apagada
ajustes-estado-cortafuegos-ping = Responde al ping
ajustes-estado-cortafuegos-sin-ping = No responde al ping
ajustes-estado-cortafuegos-ping-ipv4 = Responde al ping por IPv4
ajustes-estado-cortafuegos-ping-ipv6 = Responde al ping por IPv6
ajustes-estado-cortafuegos-regla-puesta = Regla del panel puesta (IPv4)
ajustes-estado-linea-si = Activa
ajustes-estado-linea-no = Apagada
ajustes-estado-voz-si = Encendido
ajustes-estado-voz-no = Apagado
ajustes-estado-voz-registrada = Registrado
ajustes-estado-voz-sin-registrar = Sin registrar
ajustes-estado-paso-directo-si = Activado
ajustes-estado-paso-directo-no = Desactivado
ajustes-estado-hora-si = Automática
ajustes-estado-hora-no = Sin corregir
ajustes-estado-diagnostico-si = Copiando el tráfico
ajustes-estado-diagnostico-no = Apagada
ajustes-estado-dmz-activa = Activa
ajustes-estado-dmz-desactivada = Desactivada
ajustes-dato-nombres_ddns = Nombres
ajustes-dato-nombres_ddns-ninguno = Ninguno
ajustes-dato-abierto_redes = Abierto solo desde redes concretas
ajustes-dato-otras_invitadas = Otras redes de invitados
ajustes-dato-otras_invitadas-valor = { $n } de { $total } separadas
ajustes-wifi-invitada-nombre = «{ $nombre }» (red { $id })
ajustes-wifi-invitada-numero = red { $id }
ajustes-problema-wifi-invitada-sin-separar = { $n ->
    [one] La red de invitados { $redes } está encendida y no está separada de la red de casa: quien se conecte a ella llega a tus dispositivos.
   *[other] Las redes de invitados { $redes } están encendidas y no están separadas de la red de casa: quien se conecte a ellas llega a tus dispositivos.
}
ajustes-wifi-invitada-sin-separar-recomendado = Recomendado si esa red es para visitas: desde aquí todavía no se puede separar ni apagar; si la web del router lo permite, sepárala de la red de casa desde allí, o apágala si no la usas. A favor: quien se conecte a ella llega a internet, pero no a tus dispositivos. En contra: desde ella no se ven la impresora ni la tele de casa.

## Acciones de Seguridad y Sistema
ajustes-accion-apagar_gestion_remota = Apagar la gestión remota
ajustes-accion-usar_hora_neutra = Usar un servidor de hora neutro
ajuste-accion-apagar_gestion_remota-titulo = Gestión remota, apagarla
ajuste-accion-usar_hora_neutra-titulo = Hora del router, usar un servidor neutro

## Qué pasa ahora (la recomendación de la tarjeta)
ajustes-problema-seguridad-activa-encendida = La gestión remota está encendida: el operador puede entrar en el router desde internet y cambiar cualquier ajuste sin preguntarte.
ajustes-problema-seguridad-cortafuegos-ping = El router responde al ping desde internet: cualquiera puede saber que tu conexión está encendida.
ajustes-problema-seguridad-cortafuegos-ping-ipv4 = El router responde al ping que llega de internet por IPv4: cualquiera puede saber que tu conexión está encendida.
ajustes-problema-seguridad-cortafuegos-ping-ipv6 = El router responde al ping que llega de internet por IPv6: cualquiera puede saber que tu conexión está encendida, y la regla del panel es solo para IPv4.
ajustes-problema-seguridad-cortafuegos-servicios-cualquiera = Abierto desde cualquier sitio de internet: { $servicios }.
ajustes-problema-sistema-activa-false = El router no se pone en hora por internet: su reloj se va desajustando, y tras un corte de luz puede quedarse con una hora muy distinta.
ajustes-problema-sistema-servidor_1 = El router se pone en hora con { $valor }: depende de quien gestione ese servidor.
ajustes-problema-sistema-espejo-true = La copia del tráfico está encendida: quien se enchufe a esa toma puede ver todo lo que hace tu casa en internet.
ajustes-problema-sistema-envio-true = El router envía su registro a otro equipo: ese equipo recibe, sin cifrar, un registro que puede decir qué dispositivos de tu casa se conectan y cuándo.
ajustes-problema-red_local-principal = Tus dispositivos preguntan los nombres de las webs a { $valor }: si es el propio router, tus consultas se resuelven en el operador.
ajustes-problema-telefono-tonos-en_la_voz = Las teclas que pulsas en una llamada van mezcladas con la voz: si la llamada se oye mal, un menú por teléfono puede no reconocerlas.
ajustes-problema-telefono-tonos-mensajes = Las teclas que pulsas en una llamada van como mensajes aparte: si el operador no lo admite, los menús por teléfono no las reciben.
ajustes-problema-telefono-activo-true = El teléfono por internet está encendido: el router se conecta al servidor de voz del operador, aunque no tengas un teléfono fijo conectado.

## Franja de resumen de Internet, Seguridad, Teléfono y Sistema

## Interruptores con su propio nombre, columna única del detalle y acciones de Internet y Teléfono
ajustes-interruptor-dns-si = Relé DNS activado
ajustes-interruptor-dns-no = Relé DNS desactivado
ajustes-interruptor-hora-si = Hora automática activada
ajustes-interruptor-hora-no = Hora automática desactivada
ajustes-interruptor-servidores-si = Teléfono por internet encendido
ajustes-interruptor-servidores-no = Teléfono por internet apagado
ajustes-detalle-opciones = Opciones
ajustes-accion-activar_rele = Activar el relé
ajustes-accion-desactivar_rele = Desactivar el relé
ajustes-accion-encender_voz = Encender el teléfono por internet
ajustes-accion-apagar_voz = Apagar el teléfono por internet
ajuste-accion-activar_rele-titulo = Relé DNS, activarlo
ajuste-accion-desactivar_rele-titulo = Relé DNS, desactivarlo
ajuste-accion-encender_voz-titulo = Teléfono por internet, encenderlo
ajuste-accion-apagar_voz-titulo = Teléfono por internet, apagarlo
ajustes-problema-sistema-servidor_2 = El servidor de reserva es { $valor }: depende de quien gestione ese servidor.

## DMZ y control parental (Puertos)
ajustes-problema-puertos-dmz = Todo lo que llega de internet va a { $ip }: ese dispositivo queda expuesto como si no hubiera router delante.
ajustes-problema-puertos-dmz-sin-ip = Todo lo que llega de internet va a un dispositivo de tu casa: queda expuesto como si no hubiera router delante.
ajustes-puertos-dmz-recomendado = Recomendado si ese dispositivo no es un router propio que se protege solo: quita la DMZ desde la web del router y abre solo los puertos que necesite; el panel no puede hacerlo. A favor: el dispositivo deja de recibir todo lo que llega de internet y solo queda abierto lo que tú decidas. En contra: lo que dependía de la DMZ, como una consola o un servidor, puede dejar de funcionar hasta que abras sus puertos.
ajustes-puertos-parental = El router no lo tiene. Lo más parecido es un filtro que bloquea las webs para adultos en toda la casa.
ajustes-puertos-parental-titulo = Control parental
ajustes-puertos-parental-enlace = Poner el filtro familiar

## Copia de la configuración (al pie de Sistema)
copia-router-titulo = Copia de la configuración
copia-router-desc = Todos los ajustes del router en un fichero, para recuperarlos si un día hay que restaurarlo.
copia-router-secretos = Lleva todas las contraseñas: guárdalo en un sitio seguro.
copia-router-descargar = Descargar copia
copia-router-preparando = Preparando la copia…
copia-router-hecha = Descargada: { $nombre } ({ $kb } KB).
copia-router-en-curso = Hay un cambio en curso: espera a que termine y prueba otra vez.
copia-router-error = No se ha podido descargar la copia. Prueba otra vez dentro de un momento.
copia-router-sin-router = El router todavía no está configurado en el panel.

## Registro del router (al pie de Sistema)
registro-router-titulo = Registro del router
registro-router-desc = Lo que el router va anotando: arranques, conexiones, accesos a su web y avisos. Se lee al pulsar el botón, igual que lo descarga la web del router, y no cambia ningún ajuste.
registro-router-leer = Leer el registro
registro-router-volver = Volver a leer
registro-router-leyendo = Leyendo…
registro-router-descargar = Descargar
registro-router-filtrar = Filtrar líneas
registro-router-recortado = El registro es muy largo: solo se ven sus últimas líneas.
registro-router-vacio = El registro está vacío.
registro-router-apagado = El router tiene el registro apagado y no anota nada. Enciéndelo con «Guardar el registro», en «Registro del sistema» de esta pestaña.
registro-router-sin-coincidencias = Ninguna línea contiene lo que has escrito.
registro-router-error = No se ha podido leer el registro. Prueba otra vez dentro de un momento.
registro-router-sin-router = El router todavía no está configurado en el panel.

ajustes-parcial = En el { $modelo } hay ajustes que se ven, pero que todavía no se pueden cambiar desde aquí.
