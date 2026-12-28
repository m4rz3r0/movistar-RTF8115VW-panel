# Router: router settings. Its first page is the connection.
router-conexion = Router connection

## Credentials
router-credenciales = Sign-in details
router-texto = The panel uses these details to connect. Saving them here does not change the router.
router-sin-configurar = The router is not configured yet.
router-url = Router address
router-usuario = Router username
router-contrasena = Password the panel uses
router-contrasena-ayuda = Leave this field blank to keep the saved password. Select the eye to view it. You may need to enter your panel password.
router-probar = Test the connection
router-guardar = Save the credentials
router-error-escribe-contrasena = With another address or username, type the password too: the saved one is only used with the saved details.
router-guardadas = Credentials saved: the panel now uses the new ones.
router-guardar-sin-comprobar = Save without checking
router-sin-comprobar-nota = Sure the password is right? If the router won't let anyone in right now (for example, because it has locked sign-in after several failed attempts), save it anyway: the panel will use it as soon as the router allows. If it is wrong, the panel will not be able to read the router.
router-guardadas-sin-comprobar = Credentials saved without checking: the panel will sign in with them as soon as the router allows.

## Firmware
router-firmware-titulo = Firmware
router-firmware = Firmware: { $firmware }
router-firmware-desconocido = Firmware: not read yet
router-modo-solo-lectura = Read only. The model or firmware has not been verified.
router-modo-escritura = Changes are allowed
router-modo-parcial = Only the changes verified on this model can be made
router-confirmar-texto = Confirm this firmware only if you have checked that it is compatible. This enables the changes supported by your model.
router-confirmar = Confirm the firmware
router-modelo-sin-probar = The panel has not been tested with the { $modelo } model: its writes have not been checked on that router and the panel stays read-only. Confirming the firmware only applies to another version of a tested model.

## Router network
router-red-titulo = Router network
router-red-texto = What the panel has detected about the router. The internet connection is the one the change safety net watches: if it goes down while a change is being watched, the change is undone.
router-red-sin-detectar = The router network has not been detected yet.
router-red-internet = Internet: { $conexion }
router-red-internet-tipo = Internet: { $conexion } ({ $tipo })
router-red-internet-sin-detectar = Internet: not detected
router-red-lan = LAN { $subred }
router-red-lan-sin-detectar = LAN: not detected
router-red-telefonia-si = Phone: yes
router-red-telefonia-no = Phone: no
router-red-television-si = TV: yes
router-red-television-no = TV: no
router-red-tipo-pppoe = PPPoE
router-red-tipo-dhcp = DHCP
router-red-tipo-estatica = static IP
router-red-tipo-otro = other type
router-red-conexion = Internet connection
router-red-conexion-ayuda = Usually the detected one. Pick another only if the panel gets it wrong.
router-red-automatica = Automatic: the detected one ({ $conexion })
router-red-automatica-sin-detectar = Automatic: the detected one (none yet)
router-red-manual-no-existe = The chosen connection, { $conexion }, does not exist on the router: the detected one is used meanwhile.
router-red-guardar = Save the connection
router-red-guardada = Internet connection saved.
router-red-redetectar = Detect again
router-red-redetectada = Router network detected again.
router-error-cambio-en-curso = A change is in progress on the router: wait for it to finish before changing the internet connection or detecting it again.
router-error-conexion-no-existe = The router has no connection named { $nombre }.

## Change the router password
contrasena-router-titulo = Change the router password
contrasena-router-texto = Changes the password of the router's web interface. From then on, the panel logs in with the new one and you will need it too to log in to the router. The panel tries the new one before keeping it and, if anything fails, puts the previous one back.
contrasena-router-nueva = New password
contrasena-router-nueva-ayuda = { $min } to { $max } characters: unaccented letters, digits, spaces and the symbols on an English keyboard, except "`". No space at the start or the end, and never two in a row. Press the eye to check what you have typed.
contrasena-router-solo-lectura = It cannot be changed while the panel is read-only: first confirm the firmware in the "Firmware" card.
contrasena-router-cambiar = Change the password
contrasena-router-cambiando = Changing…
contrasena-router-cambiada = Router password changed: the panel now logs in with the new one. Use the new one too to log in to the router's web interface yourself.
contrasena-router-confirmar-titulo = Change the router password?
contrasena-router-confirmar-texto = The router will have the new password. From then on, the new one is used to log in to the router (also from its own web interface); the panel does so by itself.
contrasena-router-confirmar-nota = If the panel cannot log in with the new one, it puts the previous one back. It takes a few seconds: do not close the page.
contrasena-router-confirmar-boton = Change the password
# The keys contrasena-router-error-* and contrasena-router-historial-nota
# (and panel-solo-lectura and comun-error-interno, in their files) are
# stored in each installation's database, in the History: never rename or
# delete them (only change their text).
contrasena-router-error-corta = The new password is too short: it needs at least { $n } characters.
contrasena-router-error-larga = The new password is too long: { $n } characters at most.
contrasena-router-error-control = The new password cannot contain line breaks, tabs or other invisible characters.
contrasena-router-error-caracter = The new password can only contain unaccented letters, digits, spaces and the symbols on an English keyboard, except "`": no accented letters or other symbols.
contrasena-router-error-espacios = The new password cannot start or end with a space, or have two spaces in a row.
contrasena-router-error-igual = The new password is the same one the router already has.
contrasena-router-error-en-curso = Another change is in progress on the router: wait for it to finish before changing the password.
contrasena-router-error-sin-router = The panel does not know how to log in to the router yet: save its address, username and password first.
contrasena-router-error-sin-comprobar = It has not been tried on this router model yet. Change it on the router's web interface and then type the new one on this page, under "Password the panel uses".
contrasena-router-error-sondeo = The panel could not pause its router readings in time and has changed nothing. Try again in a moment.
contrasena-router-error-rechazada = The router did not accept the new password: it keeps the previous one, and so does the panel.
contrasena-router-error-restaurada = The panel could not check that the new password works, so it has put the previous one back on the router. Nothing has changed.
contrasena-router-error-no-guardada = The router accepted the new password, but the panel could not save it, so it has put the previous one back. Nothing has changed.
contrasena-router-error-grave = The panel cannot log in to the router with either the new password or the previous one. To get access back, log in to the router's web interface (try the new one and, if that fails, the previous one) and set by hand the password the panel has saved: press the eye in "Password the panel uses to log in to the router", on this same page, to see it.
contrasena-router-historial-nota = This change cannot be undone from here: to set another password, change it again in Settings → Router connection.
contrasena-router-enlace = Change the router password
contrasena-router-enlace-texto = It is changed in Settings → Router connection, next to the password the panel logs in with.

## Features this router does not allow from the panel
funcion-sin-comprobar = This feature has not been checked on this router: the panel does not use it.
campo-no-lo-guarda-este-router = This router does not store this value: it is shown, but cannot be changed.
funcion-no-disponible-sin-ping = On this router, turning off the ping reply is not enough: another operator rule still allows it.
