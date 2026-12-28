# The home page: the house, its devices and everyday things.
casa-bien = All good
casa-bien-que = Internet has been up for { $t }.
casa-sin-internet = No internet
casa-sin-internet-que = The router is on, but it has no connection.
casa-sin-internet-desde = The router is on, but it has had no connection for { $t }.
casa-sin-fibra-que = No signal is coming through the fibre. Check that the router's thin cable is plugged in properly; if it is, it's a Movistar fault.
casa-sin-router = The router isn't responding
casa-sin-router-que = It may be off or restarting. The panel keeps trying.
casa-primera = Looking at the router…
casa-primera-que = The first time takes a few seconds.
casa-sin-configurar = The router isn't connected yet
casa-sin-configurar-que = Give the panel the router's username and password to start.
casa-conectar = Connect the router
casa-escena = The internet, the router and your home
casa-trafico = In use right now: download and upload

## Actions
casa-abrir-puerto = Open a port
casa-reiniciar = Restart
casa-lento = Slow?
casa-cerrar = Close
casa-copiar = Copy
casa-copiado = Copied
casa-guardar = Save
casa-otra-vez = Again
casa-abrir-web-router = Open the router's website

## Sharing the WiFi
casa-wifi-titulo = Share the WiFi
casa-wifi-cual = Which network
casa-wifi-pista = Point your phone's camera at it
casa-wifi-qr = Code to join { $red }
casa-wifi-clave = WiFi password
casa-wifi-sin-leer = The router doesn't let the panel read this network's password.
casa-wifi-cambiar = Change the name or password
casa-wifi-apagada = No network is on.
casa-wifi-ir = Go to WiFi

## Restarting
casa-reiniciar-texto = Your home will be without internet and WiFi for about 3 minutes. Then it comes back by itself.
casa-reiniciar-si = Restart now
casa-reiniciar-pidiendo = Asking the router…
casa-reiniciar-volviendo = The router is restarting. You can close this.
casa-reiniciar-lleva = { $s } s
casa-reiniciar-hecho = It's back.
casa-reiniciar-sin-comprobar = This hasn't been tested from here on your model yet. Do it on its website, or turn it off and on.

## Slow?
casa-lento-midiendo = Measuring your connection to the house…
casa-lento-sin-internet = There's no connection
casa-lento-sin-internet-que = The router has no internet right now. Restarting it usually fixes it.
casa-lento-wifi = It's this device's WiFi
casa-lento-wifi-que = The connection to the router is already slow. Get closer to it or switch to the 5 GHz network.
casa-lento-ocupado = The line is busy
casa-lento-ocupado-que = Someone at home is downloading a lot. It'll be fine again once they finish.
casa-lento-cortes = It keeps dropping
casa-lento-cortes-que = There have been several outages in the last 24 hours. If it goes on, call Movistar.
casa-lento-fibra = The fibre signal is weak
casa-lento-fibra-que = Little light is coming through the cable. Check that it isn't bent; if not, call Movistar.
casa-lento-router = The router is short of memory
casa-lento-router-que = Restarting it usually fixes it.
casa-lento-bien = Everything is fine at home
casa-lento-bien-que = If a website or app is slow, the problem is outside your home.
casa-lento-p-aqui = From here to the router
casa-lento-p-no = Couldn't be measured
casa-lento-p-router = Router
casa-lento-p-fibra = Fibre signal
casa-lento-p-cortes = Outages in 24 h
casa-lento-p-cortes-n = { $n ->
    [0] None
   *[other] { $n }
}
casa-lento-p-uso = Downloading now
casa-router-lleva = On for { $t }

## Devices
casa-equipos = { $n ->
    [0] Nobody is connected
    [one] 1 connected
   *[other] { $n } connected
}
casa-equipos-leyendo = Checking who's connected…
casa-equipos-fuera = { $n ->
    [one] 1 away
   *[other] { $n } away
}
casa-nuevo = New
casa-visto-hace = Left { $t } ago
casa-via-ninguna = Not connected
casa-via-cable = By cable
casa-via-wifi24 = 2.4 GHz WiFi
casa-via-wifi5 = 5 GHz WiFi
casa-via-invitados = Guest WiFi
casa-senal-buena = Good signal
casa-senal-justa = Fair signal
casa-senal-floja = Weak signal
casa-equipo-sin-nombre = No name
casa-equipo-pista = Give it a name
casa-equipo-nombre = Device name
casa-equipo-dibujo = Change the picture
casa-equipo-conexion = Connection
casa-equipo-ip = IP address
casa-equipo-mac = MAC
casa-equipo-fija = Fixed
casa-equipo-fijar = Fix its IP
casa-equipo-mas = Change its IP
casa-equipo-error = That device doesn't exist.
casa-equipo-nuevo = It showed up recently. Do you know it?
casa-equipo-lo-conozco = Yes, I know it
casa-equipo-no = If it's nobody's at home, change the WiFi password.
casa-tipo-movil = Phone
casa-tipo-tableta = Tablet
casa-tipo-portatil = Laptop
casa-tipo-ordenador = Computer
casa-tipo-tele = TV
casa-tipo-consola = Console
casa-tipo-camara = Camera
casa-tipo-altavoz = Speaker
casa-tipo-domotica = Smart home
casa-tipo-impresora = Printer
casa-tipo-servidor = Server
casa-tipo-otro = Other

## Settings index
indice-router = Router
indice-cuidar = Looking after it
indice-panel = Panel
indice-internet = The connection and the fibre
indice-red_local = Fixed IPs, DHCP and DNS
indice-seguridad = Firewall and Movistar remote access
indice-telefono = The landline over fibre
indice-sistema = Time, backup and log
indice-mejoras = Recommended security and privacy
indice-historial = What changed, with undo
indice-partida = How it was at install
indice-partida-que = What has changed since
indice-biblioteca = Every router function, unfiltered
indice-conexion = Router connection
indice-conexion-que = Address, username and password
indice-usuario = Users and appearance
indice-usuario-que = Who gets in, theme and time zone
indice-salir = Log out ({ $usuario })

## Las últimas 24 horas
casa-dia-nada = No outages in 24 hours
casa-dia-uno = One outage at { $hora }, for { $t }
casa-dia-varios = { $n } outages in 24 hours, { $t } in total
casa-wifi-cambiar-web = Change it on the router’s website
casa-lento-sin-fibra = No fibre signal

## Abrir un puerto
casa-puertos-conocidos = Common ones
casa-puertos-reglas-hacer = Open
casa-puertos-reglas-puerto-n = Port { $puerto }

## Cuando no se sabe
casa-sesion = You have been logged out
casa-sesion-que = Log in again to go on.
casa-sin-panel = Can't reach the panel
casa-sin-panel-que = Are you on the home WiFi? What's below is from { $hora }.
casa-equipos-estaban = { $n ->
    [one] 1 was connected
   *[other] { $n } were connected
}
