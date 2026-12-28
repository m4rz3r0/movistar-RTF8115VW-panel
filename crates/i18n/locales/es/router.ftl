# Router: ajustes del router. Su primera página es la conexión.
router-conexion = Conexión con el router

## Credenciales
router-credenciales = Datos de acceso
router-texto = Estos datos permiten que el panel se conecte al router. Guardarlos aquí no modifica el router.
router-sin-configurar = El router aún no está configurado.
router-url = Dirección del router
router-usuario = Usuario del router
router-contrasena = Contraseña que usa el panel
router-contrasena-ayuda = Deja el campo vacío para conservar la contraseña. Pulsa el ojo para verla. El panel puede pedirte tu contraseña de acceso.
router-probar = Probar la conexión
router-guardar = Guardar los datos de acceso
router-error-escribe-contrasena = Con otra dirección u otro usuario, escribe también la contraseña: la guardada solo se usa con los datos guardados.
router-guardadas = Datos de acceso guardados: el panel ya usa los nuevos.
router-guardar-sin-comprobar = Guardar sin comprobar
router-sin-comprobar-nota = ¿Seguro que la contraseña es buena? Si ahora el router no deja entrar (por ejemplo, porque tiene bloqueado el inicio de sesión tras varios intentos fallidos), guárdala igualmente: el panel la usará en cuanto el router le deje. Si está mal, el panel no podrá leer el router.
router-guardadas-sin-comprobar = Datos de acceso guardados sin comprobar: el panel entrará con ellos en cuanto el router le deje.

## Firmware
router-firmware-titulo = Firmware
router-firmware = Firmware: { $firmware }
router-firmware-desconocido = Firmware: aún sin leer
router-modo-solo-lectura = Solo lectura. Falta verificar el modelo o el firmware.
router-modo-escritura = Se pueden hacer cambios
router-modo-parcial = Se pueden hacer solo los cambios comprobados en este modelo
router-confirmar-texto = Confirma la versión solo si has comprobado que es compatible. Podrás hacer los cambios admitidos por este modelo.
router-confirmar = Confirmar el firmware
router-modelo-sin-probar = El panel no se ha probado con el modelo { $modelo }, así que solo puedes ver sus ajustes, no cambiarlos. Confirmar el firmware solo sirve para otra versión de un modelo probado.

## Red del router
router-red-titulo = Red del router
router-red-texto = Lo que se ha detectado del router. Después de cada cambio que pueda cortar la conexión se vigila internet: si se cae, el cambio se deshace.
router-red-sin-detectar = Aún no se ha detectado la red del router.
router-red-internet = Internet: { $conexion }
router-red-internet-tipo = Internet: { $conexion } ({ $tipo })
router-red-internet-sin-detectar = Internet: sin detectar
router-red-lan = LAN { $subred }
router-red-lan-sin-detectar = LAN: sin detectar
router-red-telefonia-si = Telefonía: sí
router-red-telefonia-no = Telefonía: no
router-red-television-si = Televisión: sí
router-red-television-no = Televisión: no
router-red-tipo-pppoe = PPPoE
router-red-tipo-dhcp = DHCP
router-red-tipo-estatica = IP fija
router-red-tipo-otro = otro tipo
router-red-conexion = Conexión a internet
router-red-conexion-ayuda = Normalmente, la detectada. Elige otra solo si no es la tuya.
router-red-automatica = Automática: la detectada ({ $conexion })
router-red-automatica-sin-detectar = Automática: la detectada (ninguna por ahora)
router-red-manual-no-existe = La conexión elegida, { $conexion }, no existe en el router: mientras, se usa la detectada.
router-red-guardar = Guardar la conexión
router-red-guardada = Conexión a internet guardada.
router-red-redetectar = Volver a detectar
router-red-redetectada = Red del router detectada de nuevo.
router-error-cambio-en-curso = Hay un cambio en curso en el router: espera a que termine para cambiar la conexión a internet o volver a detectarla.
router-error-conexion-no-existe = El router no tiene ninguna conexión { $nombre }.

## Cambiar la contraseña del router
contrasena-router-titulo = Cambiar la contraseña del router
contrasena-router-texto = Cambia la contraseña de la web del router. Desde ese momento, el panel entra con la nueva y tú también tendrás que usarla para entrar en el router. El panel prueba la nueva antes de quedarse con ella y, si algo falla, vuelve a poner la anterior.
contrasena-router-nueva = Contraseña nueva
contrasena-router-nueva-ayuda = Entre { $min } y { $max } caracteres: letras sin tilde, números, espacios y signos del teclado inglés, sin «`». Sin espacio al principio ni al final, ni dos seguidos. Pulsa el ojo para comprobar lo que has escrito.
contrasena-router-solo-lectura = Ahora no se puede cambiar: primero confirma el firmware en la tarjeta «Firmware».
contrasena-router-cambiar = Cambiar la contraseña
contrasena-router-cambiando = Cambiando…
contrasena-router-cambiada = Contraseña del router cambiada: el panel ya entra con la nueva. Para entrar tú en la web del router, usa también la nueva.
contrasena-router-confirmar-titulo = ¿Cambiar la contraseña del router?
contrasena-router-confirmar-texto = El router pasará a tener la contraseña nueva. A partir de ese momento, para entrar en el router (también desde su propia web) se usa la nueva; el panel lo hará solo.
contrasena-router-confirmar-nota = Si el panel no consigue entrar con la nueva, vuelve a poner la anterior. Tarda unos segundos: no cierres la página.
contrasena-router-confirmar-boton = Cambiar la contraseña
# Las claves contrasena-router-error-* y contrasena-router-historial-nota
# (y panel-solo-lectura y comun-error-interno, en sus ficheros) se guardan
# en la base de datos de cada instalación, en el Historial: no se renombran
# ni se borran (solo se cambia su texto).
contrasena-router-error-corta = La contraseña nueva es demasiado corta: tiene que tener al menos { $n } caracteres.
contrasena-router-error-larga = La contraseña nueva es demasiado larga: como mucho { $n } caracteres.
contrasena-router-error-control = La contraseña nueva no puede llevar saltos de línea, tabuladores ni otros caracteres invisibles.
contrasena-router-error-caracter = La contraseña nueva solo puede llevar letras sin tilde, números, espacios y signos del teclado inglés, sin «`»: ni ñ, ni tildes, ni otros símbolos.
contrasena-router-error-espacios = La contraseña nueva no puede empezar ni acabar con un espacio, ni llevar dos espacios seguidos.
contrasena-router-error-igual = La contraseña nueva es la misma que ya tiene el router.
contrasena-router-error-en-curso = Hay otro cambio en curso en el router: espera a que termine para cambiar la contraseña.
contrasena-router-error-sin-router = Guarda primero la dirección, el usuario y la contraseña con los que se entra en el router.
contrasena-router-error-sin-comprobar = Con este modelo de router todavía no se ha probado. Cámbiala en la web del router y escribe después la nueva en esta página, en «Contraseña que usa el panel».
contrasena-router-error-sondeo = No se pudo parar a tiempo la lectura del router y no se ha cambiado nada. Vuelve a intentarlo en un momento.
contrasena-router-error-rechazada = El router no aceptó la contraseña nueva: sigue con la anterior, y el panel también.
contrasena-router-error-restaurada = El panel no pudo comprobar que la contraseña nueva funciona, así que ha vuelto a poner la anterior en el router. No ha cambiado nada.
contrasena-router-error-no-guardada = El router aceptó la contraseña nueva, pero el panel no pudo guardarla, así que ha vuelto a poner la anterior. No ha cambiado nada.
contrasena-router-error-grave = El panel no consigue entrar en el router ni con la contraseña nueva ni con la anterior. Para recuperar el acceso, entra en la web del router (prueba con la nueva y, si no, con la anterior) y pon a mano la contraseña que el panel tiene guardada: la ves pulsando el ojo en «Contraseña con la que el panel entra en el router», en esta misma página.
contrasena-router-historial-nota = Este cambio no se puede deshacer desde aquí: para poner otra contraseña, vuelve a cambiarla en Ajustes → Conexión con el router.
contrasena-router-enlace = Cambiar la contraseña del router
contrasena-router-enlace-texto = Se cambia en Ajustes → Conexión con el router, junto a la contraseña con la que entra el panel.

## Funciones que este router no permite hacer desde el panel
funcion-sin-comprobar = Esta función no se ha comprobado en este router, así que no se usa.
campo-no-lo-guarda-este-router = Este router no guarda este dato: se ve, pero no se puede cambiar.
funcion-no-disponible-sin-ping = En este router, quitar la respuesta al ping no basta: otra regla del operador lo sigue permitiendo.
