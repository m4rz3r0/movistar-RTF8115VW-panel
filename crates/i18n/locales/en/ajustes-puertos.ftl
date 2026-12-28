# Settings in the Ports section: forwarding rules, UPnP and protocol helpers.

## Open ports
ajuste-puertos-reglas-titulo = Open ports
ajuste-puertos-reglas-desc = Lets something on the internet reach a device in your home, such as a console, a camera or a game server.
ajuste-puertos-reglas-ayuda = Each rule lets what arrives from the internet on a port through to a specific device on your network. That device becomes exposed: only open what its manual asks for and delete rules you no longer use. Give the device a fixed IP first; otherwise the rule may end up pointing at another one.
ajuste-puertos-reglas-nombre = Name
ajuste-puertos-reglas-nombre-desc = To recognise it in the list.
ajuste-puertos-reglas-protocolo = Protocol
ajuste-puertos-reglas-protocolo-desc = If it needs both, choose “TCP and UDP”.
ajuste-puertos-reglas-protocolo-tcp = TCP
ajuste-puertos-reglas-protocolo-tcp-desc = The most common.
ajuste-puertos-reglas-protocolo-udp = UDP
ajuste-puertos-reglas-protocolo-udp-desc = Online games, calls and live video.
ajuste-puertos-reglas-externo_desde = Internet port (from)
ajuste-puertos-reglas-externo_desde-desc = The port reached from the internet, from 1 to 65535. For a single port, enter the same number in "from" and "to".
ajuste-puertos-reglas-externo_hasta = Internet port (to)
ajuste-puertos-reglas-externo_hasta-desc = The last port of the range that is opened. It must be equal to or greater than the first.
ajuste-puertos-reglas-destino = Destination device (IP)
ajuste-puertos-reglas-destino-desc = The IP address of the device on your network that receives what comes in, for example 192.168.1.60.
ajuste-puertos-reglas-interno_desde = Device port (from)
ajuste-puertos-reglas-interno_desde-desc = The port the device listens on. It is almost always the same as the internet one.
ajuste-puertos-reglas-interno_hasta = Device port (to)
ajuste-puertos-reglas-interno_hasta-desc = The last port of the range on the device. The range must be the same size as the internet one.
ajuste-puertos-reglas-activa = Active
ajuste-puertos-reglas-activa-desc = If you turn it off, the rule is kept but the port stays closed.
ajuste-puertos-reglas-activa-recomendado = Recommended if you want the port to open as soon as you save the rule. Pros: the game or device works straight away. Cons: from then on the device is exposed to the internet on that port; turn the rule off or delete it when you no longer use it.
ajuste-puertos-reglas-protocolo-ambos = TCP and UDP
ajuste-puertos-reglas-protocolo-ambos-desc = Two rules are saved in a single change.
ajuste-puertos-reglas-paso-igual = Same as the TCP rule, but with the UDP protocol.
ajuste-puertos-reglas-paso-igual-sin-el-primero = With the same details as the TCP rule above, which will not be applied, but with the UDP protocol.
ajuste-puertos-reglas-abrir = Open a port
ajuste-puertos-reglas-nueva = Open a port
ajuste-puertos-reglas-cambiar = Change the rule
ajuste-puertos-reglas-puerto = Internet port
ajuste-puertos-reglas-puerto-desc = A number (8080) or a range (27015-27030).
ajuste-puertos-reglas-dispositivo = Device
ajuste-puertos-reglas-dispositivo-desc = It is exposed to the internet. Better one with a fixed IP.
ajuste-puertos-reglas-dispositivo-elegir = Choose a device
ajuste-puertos-reglas-otra-ip = Another IP…
ajuste-puertos-reglas-puerto-distinto = The device uses a different port
ajuste-puertos-reglas-interno = Port on the device
ajuste-puertos-reglas-interno-desc = Leave it empty if it is the same as the internet one.
ajuste-puertos-reglas-col-protocolo = Protocol
ajuste-puertos-reglas-col-externo = External port
ajuste-puertos-reglas-col-destino = Device
ajuste-puertos-reglas-col-activa = Active
ajuste-puertos-reglas-hacia = { $puerto } → { $ip }
ajuste-puertos-reglas-estado-abierta = Open
ajuste-puertos-reglas-estado-cerrada = Closed
ajuste-puertos-reglas-estado-sin-destino = No device
ajuste-puertos-reglas-en_marcha = Applied by the router
ajuste-puertos-reglas-en_marcha-desc = Whether the router really forwards what arrives on that port. A rule can be turned on and still not be applied: for example, if it lacks the internet connection it comes in through.
ajuste-puertos-reglas-en_marcha-motivo = The router decides this: it is shown, but cannot be changed.
ajuste-puertos-reglas-en_marcha-aplicada = Yes
ajuste-puertos-reglas-en_marcha-aplicada-desc = The router forwards what arrives on that port.
ajuste-puertos-reglas-en_marcha-no_aplicada = No
ajuste-puertos-reglas-en_marcha-no_aplicada-desc = The router has it saved, but forwards nothing. Edit or delete it and open the port again.
ajuste-puertos-reglas-estado-no-aplicada = Not applied
ajuste-puertos-reglas-a-ip = { $puerto } on the device
ajuste-puertos-reglas-destino-perdido-desc = The router doesn't know any device or fixed IP with that address. If the device is gone, delete the rule; if its IP changed, edit it (and give it a fixed IP so it doesn't happen again).
ajuste-puertos-reglas-borrar-de = Delete the rule { $nombre }
ajuste-puertos-reglas-activa-de = Rule { $nombre } active
ajuste-puertos-reglas-vacia = No port is open. Only open one if a game or device asks you to.
ajuste-puertos-reglas-error-puerto = Type a port from 1 to 65535, like 8080, or a range with a hyphen, like 27015-27030.
ajuste-puertos-reglas-error-dispositivo = Choose a device or type its IP.
ajuste-puertos-reglas-error-invertido = The first port of the range must be lower than the last, like 27015-27030.
ajuste-puertos-reglas-error-distintos = The range on the device must have as many ports as the internet one.
ajuste-puertos-reglas-error-solapa = That port is already open in another rule with the same protocol: choose another port or change that rule.
ajuste-puertos-reglas-error-fuera = That IP isn't a device on your network. It must be on the same network as the router ({ $router }), but not the router's own.
ajuste-puertos-reglas-error-cero = Port 0 doesn't exist: ports go from 1 to 65535.
ajuste-puertos-reglas-error-sin-internet = The panel does not know which is your internet connection, and the rule needs it to work. Choose it in Settings → Router connection.
ajuste-puertos-reglas-error-cambiada = That rule has changed since you opened the page (perhaps from another window). Reload the page and try again.

## Automatic port opening (UPnP)
ajuste-puertos-upnp-titulo = Automatic port opening (UPnP)
ajuste-puertos-upnp-desc = Lets the devices on your network open ports by themselves, without you creating rules.
ajuste-puertos-upnp-ayuda = Some consoles and peer-to-peer (P2P) download programs use it to play online or connect better; if you turn it off, they may report a restricted connection and you may have to open their ports by hand. On the other hand, with UPnP any program on your network, including a malicious one, can open ports without asking.
ajuste-puertos-upnp-activo = UPnP on
ajuste-puertos-upnp-activo-desc = If you turn it on, the devices on your network can open ports to the internet without asking.
ajuste-puertos-upnp-activo-recomendado = Recommended if you prefer to decide which ports are opened. Pros: no program on your network, not even a malicious one, can open ports without you knowing. Cons: some consoles and download programs may warn of a restricted connection, and you may have to open their ports by hand.

## Protocol helpers (ALG)
ajuste-puertos-alg-titulo = Protocol helpers (ALG)
ajuste-puertos-alg-desc = Router helpers that let some older programs work through it: file transfer, internet calls, private networks and video conferencing.
ajuste-puertos-alg-ayuda = Each helper adjusts the traffic of one kind of program so it gets through the router properly. With one turned off, that kind of program may not work from your network; with the calls helper turned on, the phones or calling apps on your network sometimes fail.
ajuste-puertos-alg-ftp = File transfer (FTP)
ajuste-puertos-alg-ftp-desc = Makes file transfer programs that use FTP active mode work.
ajuste-puertos-alg-sip = Internet calls (SIP)
ajuste-puertos-alg-sip-desc = Adjusts the internet calls of devices on your network. Current phones and calling apps already know how to get through the router on their own.
ajuste-puertos-alg-pptp = Private networks (PPTP)
ajuste-puertos-alg-pptp-desc = Lets the computers on your network connect to older PPTP private networks (VPN).
ajuste-puertos-alg-h323 = Video conferencing (H.323)
ajuste-puertos-alg-h323-desc = Makes older video conferencing equipment that uses H.323 work.

## Exposed device (DMZ), read-only
ajuste-puertos-dmz-titulo = Exposed device (DMZ)
ajuste-puertos-dmz-desc = A device in your home that receives everything that arrives from the internet without a port rule.
ajuste-puertos-dmz-ayuda = With the DMZ on, the router sends that device everything that arrives from the internet and has no rule of its own: it is exposed as if there were no router in front of it. It is sometimes used with a games console or with your own router behind this one.
ajuste-puertos-dmz-motivo = The panel can't change the DMZ: do it from the router's web page.
ajuste-puertos-dmz-equipo = Device (IP)
ajuste-puertos-dmz-equipo-desc = The IP address of the device that receives everything that arrives from the internet.
ajuste-puertos-dmz-activa = On
ajuste-puertos-dmz-activa-desc = When it is on, that device receives everything that arrives from the internet without a rule.

## NAT loopback
ajuste-puertos-loopback-titulo = Reach your services from home (NAT loopback)
ajuste-puertos-loopback-desc = Lets the devices in your home reach a service on your network using your internet address or your domain, the same as from outside.
ajuste-puertos-loopback-ayuda = It is useful if you have a server at home (a website, a cloud, a camera) with an open port and you reach it with your domain: with this off, it does not load from home but works from outside. If you have nothing like that, it does not matter how it is set.
ajuste-puertos-loopback-activo = NAT loopback on
ajuste-puertos-loopback-activo-desc = If you turn it off, you will not be able to reach your services from home with your internet address; from outside they will keep working.
