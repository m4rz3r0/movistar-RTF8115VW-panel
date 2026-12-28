# Ajustes del tema Seguridad: gestión remota del operador, contraseña del
# router y cortafuegos.

## Gestión remota del operador (TR-069)
ajuste-seguridad-gestion_remota-titulo = Gestión remota del operador
ajuste-seguridad-gestion_remota-desc = Permite que tu operador vea y cambie la configuración del router a distancia, sin pasar por tu casa.
ajuste-seguridad-gestion_remota-ayuda = Con ella encendida, el operador puede actualizar el router, revisarlo cuando llamas a soporte y cambiar cualquier ajuste, incluidas las contraseñas de la wifi, sin pedirte permiso. Por ella llegan también las actualizaciones que corrigen fallos de seguridad. La otra cara es que el router queda esperando llamadas del operador desde internet: esa vía ha sido la entrada de ataques conocidos contra routers de otros operadores, aunque solo es un peligro si el router tiene un fallo sin corregir. Si la apagas, nadie de fuera puede cambiar el router, pero deja de recibir actualizaciones, el soporte técnico no puede revisarlo a distancia, la aplicación del operador para gestionar el router puede dejar de funcionar y, si el operador cambia algo de tu línea, el cambio no llegará al router. Lo que ya funciona (internet, teléfono y televisión) sigue igual. La recomendación de apagarla es para quien prioriza su privacidad y seguridad; si prefieres que el operador lo mantenga todo al día, déjala encendida.
ajuste-seguridad-gestion_remota-activa = Gestión remota
ajuste-seguridad-gestion_remota-activa-desc = Si el operador puede entrar en el router a distancia.
ajuste-seguridad-gestion_remota-activa-encendida = Encendida
ajuste-seguridad-gestion_remota-activa-encendida-desc = Recibes las actualizaciones y el soporte a distancia del operador; a cambio, puede cambiar el router sin preguntarte.
ajuste-seguridad-gestion_remota-activa-apagada = Apagada
ajuste-seguridad-gestion_remota-activa-apagada-desc = Nadie de fuera puede cambiar el router; a cambio, dejas de recibir las actualizaciones y el soporte a distancia del operador.
ajuste-seguridad-gestion_remota-activa-recomendado = Recomendado si priorizas tu privacidad y seguridad. A favor: el operador deja de poder cambiar la configuración a distancia y se cierra una vía de ataque conocida. En contra: dejarás de recibir las actualizaciones automáticas del operador, su soporte no podrá revisar el router a distancia y los cambios que haga en tu línea, también en el teléfono, no llegarán al router.

## Gestión remota: aviso periódico
ajuste-seguridad-gestion_remota_avanzado-titulo = Aviso periódico al operador
ajuste-seguridad-gestion_remota_avanzado-desc = Cada cuánto tiempo el router se pone en contacto con el operador por su cuenta.
ajuste-seguridad-gestion_remota_avanzado-ayuda = Además de cuando el operador lo llama, el router se comunica con él cada cierto tiempo para decirle que sigue ahí y preguntarle si tiene cambios o actualizaciones pendientes. Lo deja puesto el operador: si no tienes un motivo, no lo cambies. Solo cuenta con la gestión remota encendida.
ajuste-seguridad-gestion_remota_avanzado-aviso = Aviso periódico
ajuste-seguridad-gestion_remota_avanzado-aviso-desc = Si lo apagas, el router se comunica con el operador sobre todo cuando se enciende, cuando cambian algunos de sus ajustes o cuando el operador lo llama.
ajuste-seguridad-gestion_remota_avanzado-intervalo = Cada cuánto
ajuste-seguridad-gestion_remota_avanzado-intervalo-desc = El tiempo entre un aviso y el siguiente.
ajuste-seguridad-gestion_remota_avanzado-intervalo-hora = Cada hora
ajuste-seguridad-gestion_remota_avanzado-intervalo-hora-desc = El operador se entera enseguida si el router deja de responder.
ajuste-seguridad-gestion_remota_avanzado-intervalo-dia = Cada día
ajuste-seguridad-gestion_remota_avanzado-intervalo-dia-desc = Un aviso al día.
ajuste-seguridad-gestion_remota_avanzado-intervalo-semana = Cada semana
ajuste-seguridad-gestion_remota_avanzado-intervalo-semana-desc = Un aviso a la semana: el router se comunica menos con el operador.

## Gestión remota: servidor y claves
ajuste-seguridad-gestion_remota_oculto-titulo = Servidor y claves de la gestión remota
ajuste-seguridad-gestion_remota_oculto-desc = La dirección del servidor del operador y las claves con las que el router y el operador se reconocen.
ajuste-seguridad-gestion_remota_oculto-ayuda = Estos datos los pone el operador; las contraseñas salen censuradas, con un ojo para verlas. Si escribes uno mal, el operador deja de poder gestionar el router hasta que deshagas el cambio. Cámbialos solo si el operador te lo pide.
ajuste-seguridad-gestion_remota_oculto-servidor = Dirección del servidor del operador
ajuste-seguridad-gestion_remota_oculto-servidor-desc = La dirección web con la que el router se pone en contacto, por ejemplo https://gestion.example. Sin espacios, tildes ni ñ.
ajuste-seguridad-gestion_remota_oculto-usuario = Usuario ante el operador
ajuste-seguridad-gestion_remota_oculto-usuario-desc = El nombre con el que el router se presenta al servidor del operador.
ajuste-seguridad-gestion_remota_oculto-contrasena = Contraseña ante el operador
ajuste-seguridad-gestion_remota_oculto-contrasena-desc = La contraseña con la que el router se presenta al servidor del operador.
ajuste-seguridad-gestion_remota_oculto-usuario_entrada = Usuario para las llamadas del operador
ajuste-seguridad-gestion_remota_oculto-usuario_entrada-desc = El nombre que tiene que dar el operador cuando es él quien llama al router.
ajuste-seguridad-gestion_remota_oculto-contrasena_entrada = Contraseña para las llamadas del operador
ajuste-seguridad-gestion_remota_oculto-contrasena_entrada-desc = La contraseña que tiene que dar el operador cuando es él quien llama al router.

## Contraseña del router
ajuste-seguridad-contrasena_router-titulo = Contraseña del router
ajuste-seguridad-contrasena_router-desc = La contraseña con la que se entra en la web del router y con la que entra este panel.
ajuste-seguridad-contrasena_router-ayuda = Si sigue siendo la que venía en la pegatina del router, cualquiera que la vea puede entrar en él: cámbiala por una tuya. El panel prueba la nueva antes de quedarse con ella y, si algo falla, vuelve a poner la anterior.

## Cortafuegos: las reglas, solo de lectura, y la regla propia del
## panel para no responder al ping desde internet.

ajuste-seguridad-cortafuegos-titulo = Cortafuegos
ajuste-seguridad-cortafuegos-desc = Las reglas que deciden qué puede entrar en el router desde internet.
ajuste-seguridad-cortafuegos-ayuda = El router trae unas reglas del operador que deciden qué deja entrar desde internet y desde dónde. Aquí se ven por filtros, en el orden en que se aplican; cambiar una puede dejarte sin acceso desde fuera, así que revisa cada cambio antes de aplicarlo y deshazlo si algo deja de funcionar.
ajuste-seguridad-cortafuegos-motivo = Las reglas se cambian desde el editor del cortafuegos, filtro a filtro.
ajuste-seguridad-cortafuegos-filtro = Filtro
ajuste-seguridad-cortafuegos-filtro-desc = El grupo de reglas al que pertenece, según la conexión y el tipo de dirección.
ajuste-seguridad-cortafuegos-version = Direcciones
ajuste-seguridad-cortafuegos-version-desc = Si la regla vale para las direcciones IPv4 o para las IPv6.
ajuste-seguridad-cortafuegos-version-ipv4 = IPv4
ajuste-seguridad-cortafuegos-version-ipv4-desc = Las direcciones de siempre, como 192.0.2.1.
ajuste-seguridad-cortafuegos-version-ipv6 = IPv6
ajuste-seguridad-cortafuegos-version-ipv6-desc = Las direcciones nuevas, más largas.
ajuste-seguridad-cortafuegos-regla_activa = Activa
ajuste-seguridad-cortafuegos-regla_activa-desc = Si el router aplica la regla.
ajuste-seguridad-cortafuegos-protocolo = Tráfico
ajuste-seguridad-cortafuegos-protocolo-desc = El tipo de tráfico al que se aplica la regla.
ajuste-seguridad-cortafuegos-protocolo-icmp = ICMP
ajuste-seguridad-cortafuegos-protocolo-icmp-desc = Mensajes de control, como el ping.
ajuste-seguridad-cortafuegos-protocolo-tcp = TCP
ajuste-seguridad-cortafuegos-protocolo-tcp-desc = Conexiones como las de la web o SSH.
ajuste-seguridad-cortafuegos-protocolo-udp = UDP
ajuste-seguridad-cortafuegos-protocolo-udp-desc = Mensajes sueltos, como los de DNS.
ajuste-seguridad-cortafuegos-accion = Qué hace
ajuste-seguridad-cortafuegos-accion-desc = Lo que hace el router con el tráfico que encaja con la regla.
ajuste-seguridad-cortafuegos-accion-descartar = Lo descarta
ajuste-seguridad-cortafuegos-accion-descartar-desc = No contesta: para quien llama, el router no está.
ajuste-seguridad-cortafuegos-accion-rechazar = Lo rechaza
ajuste-seguridad-cortafuegos-accion-rechazar-desc = Contesta que no.
ajuste-seguridad-cortafuegos-accion-permitir = Lo deja pasar
ajuste-seguridad-cortafuegos-accion-permitir-desc = Lo deja entrar.
ajuste-seguridad-cortafuegos-icmp = Mensaje de control
ajuste-seguridad-cortafuegos-icmp-desc = Qué mensajes de control abarca la regla.
ajuste-seguridad-cortafuegos-icmp-ninguno = —
ajuste-seguridad-cortafuegos-icmp-ninguno-desc = La regla no es de mensajes de control.
ajuste-seguridad-cortafuegos-icmp-cualquiera = Cualquiera
ajuste-seguridad-cortafuegos-icmp-cualquiera-desc = Todos los mensajes de control, también el ping.
ajuste-seguridad-cortafuegos-icmp-eco = Ping (IPv4)
ajuste-seguridad-cortafuegos-icmp-eco-desc = La petición de ping de IPv4.
ajuste-seguridad-cortafuegos-icmp-eco_v6 = Ping (IPv6)
ajuste-seguridad-cortafuegos-icmp-eco_v6-desc = La petición de ping de IPv6.
ajuste-seguridad-cortafuegos-icmp-respuesta_eco = Respuesta de ping (IPv4)
ajuste-seguridad-cortafuegos-icmp-respuesta_eco-desc = La contestación a un ping de IPv4.
ajuste-seguridad-cortafuegos-icmp-inalcanzable = Destino inalcanzable (IPv4)
ajuste-seguridad-cortafuegos-icmp-inalcanzable-desc = El aviso de que no se puede llegar a un destino, en IPv4.
ajuste-seguridad-cortafuegos-icmp-tiempo_excedido = Tiempo excedido (IPv4)
ajuste-seguridad-cortafuegos-icmp-tiempo_excedido-desc = El aviso de que un paquete se ha perdido por el camino; lo usa traceroute.
ajuste-seguridad-cortafuegos-icmp-inalcanzable_v6 = Destino inalcanzable (IPv6)
ajuste-seguridad-cortafuegos-icmp-inalcanzable_v6-desc = El aviso de que no se puede llegar a un destino, en IPv6.
ajuste-seguridad-cortafuegos-icmp-paquete_grande_v6 = Paquete demasiado grande (IPv6)
ajuste-seguridad-cortafuegos-icmp-paquete_grande_v6-desc = El aviso con el que IPv6 ajusta el tamaño de los paquetes; sin él, algunas conexiones se cuelgan.
ajuste-seguridad-cortafuegos-icmp-tiempo_excedido_v6 = Tiempo excedido (IPv6)
ajuste-seguridad-cortafuegos-icmp-tiempo_excedido_v6-desc = El aviso de que un paquete se ha perdido por el camino, en IPv6.
ajuste-seguridad-cortafuegos-icmp-parametros_v6 = Problema de parámetros (IPv6)
ajuste-seguridad-cortafuegos-icmp-parametros_v6-desc = El aviso de que un paquete IPv6 venía mal formado.
ajuste-seguridad-cortafuegos-icmp-respuesta_eco_v6 = Respuesta de ping (IPv6)
ajuste-seguridad-cortafuegos-icmp-respuesta_eco_v6-desc = La contestación a un ping de IPv6.
ajuste-seguridad-cortafuegos-icmp-vecino_solicitud_v6 = Solicitud de vecino (IPv6)
ajuste-seguridad-cortafuegos-icmp-vecino_solicitud_v6-desc = La pregunta con la que IPv6 averigua la dirección de un equipo cercano; sin ella IPv6 no funciona.
ajuste-seguridad-cortafuegos-icmp-vecino_anuncio_v6 = Anuncio de vecino (IPv6)
ajuste-seguridad-cortafuegos-icmp-vecino_anuncio_v6-desc = La respuesta a una solicitud de vecino; sin ella IPv6 no funciona.
ajuste-seguridad-cortafuegos-origen = Desde
ajuste-seguridad-cortafuegos-origen-desc = De dónde puede venir el tráfico; 0.0.0.0 es cualquier sitio.
ajuste-seguridad-cortafuegos-origen_mascara = Máscara del origen
ajuste-seguridad-cortafuegos-origen_mascara-desc = Cuántas direcciones abarca el origen.
ajuste-seguridad-cortafuegos-puerto_desde = Puerto desde
ajuste-seguridad-cortafuegos-puerto_desde-desc = El primer puerto del router al que va el tráfico; 0 es cualquiera.
ajuste-seguridad-cortafuegos-puerto_hasta = Puerto hasta
ajuste-seguridad-cortafuegos-puerto_hasta-desc = El último puerto del router al que va el tráfico.
ajuste-seguridad-cortafuegos-sin-ping = No responder al ping desde internet
ajuste-seguridad-cortafuegos-sin-ping-ayuda = Añade una regla del panel que descarta el ping que llega de internet por IPv4 a la conexión del router; el ping por IPv6 sigue igual. Las reglas del operador no se tocan, y «Deshacer» quita solo esta.
ajuste-seguridad-cortafuegos-desactivada = La regla del panel está en el router pero desactivada: no descarta nada. El panel no la activa; actívala o bórrala desde la web del router.
ajuste-seguridad-cortafuegos-ya-puesta = La regla del panel ya está puesta. Es solo para IPv4: el ping por IPv6 sigue igual.
ajuste-seguridad-cortafuegos-puesta-sin-efecto = La regla del panel está puesta, pero el router sigue respondiendo al ping por otra regla del operador.
ajuste-seguridad-cortafuegos-sin-leer = No se pueden leer las reglas del cortafuegos: sin ellas, no se puede añadir la del panel.
ajuste-seguridad-cortafuegos-sin-filtro = El cortafuegos no tiene el grupo de reglas de entrada de la conexión a internet: no hay dónde poner la del panel.
ajuste-seguridad-cortafuegos-sin-ping-recomendado = Recomendado si quieres que tu router pase más desapercibido en internet. A favor: la regla descarta el ping que llega por IPv4, y a quien recorre internet buscando equipos le cuesta más ver que el tuyo está encendido. En contra: no podrás comprobar con un ping desde fuera que tu conexión funciona, y algunas pruebas del operador podrían fallar.
ajuste-seguridad-cortafuegos-activar-recomendado = Recomendado si no necesitas que el router conteste al ping desde internet: la regla del panel ya está en el router, pero desactivada, y el panel no la activa; actívala desde la web del router. A favor: descartaría el ping que llega por IPv4, y a quien recorre internet buscando equipos le costaría más ver que el tuyo está encendido. En contra: no podrás comprobar con un ping desde fuera que tu conexión funciona, y algunas pruebas del operador podrían fallar.
ajuste-seguridad-cortafuegos-revisar-recomendado = Recomendado si no entras en el router desde fuera de casa: el panel no cambia esas reglas, pero puedes pedir al operador que cierre lo que no uses. A favor: menos puertas abiertas desde internet. En contra: el operador puede necesitarlas para darte soporte o poner al día el router.
ajuste-seguridad-cortafuegos-servicio-ping = el ping
ajuste-seguridad-cortafuegos-servicio-web = la web del router
ajuste-seguridad-cortafuegos-servicio-ssh = el SSH
ajuste-seguridad-cortafuegos-servicio-gestion = la gestión remota del operador
ajuste-seguridad-cortafuegos-servicio-ping-ipv4 = el ping por IPv4
ajuste-seguridad-cortafuegos-servicio-ping-ipv6 = el ping por IPv6
ajuste-seguridad-cortafuegos-y = y
