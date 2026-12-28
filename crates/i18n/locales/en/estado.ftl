# Status page and polling warnings.
estado-titulo = Charts
estado-sub = { $modelo } · firmware { $firmware } · data from { $hora }
estado-error-actualizar = Cannot refresh the data: { $error }
estado-volver-a-entrar = Sign in again
estado-sin-configurar = Router not configured
estado-sin-configurar-sub = Set it up in Settings → Router connection.
estado-sin-conexion-router = No connection to the router
estado-sin-datos-aun = The panel has not been able to read the router yet: no data so far.
estado-reintenta = It retries on its own; this page refreshes every 10 s.
estado-esperando = Waiting for the first data from the router…
estado-esperando-sub = The first poll takes a few seconds.
estado-avisos = Warnings
estado-indicadores = Indicators

## Indicators
estado-internet = Internet
estado-desconocido = Unknown
estado-ultimo-dato = Last reading: { $valor } at { $hora }
estado-ip-publica = Public IP { $ip }
estado-sin-ip-publica = No public IP
estado-sin-conexion-desde = Disconnected for
estado-tiempo-conexion = Connected for
estado-router-encendido = Router up for
estado-desde = since { $desde }
estado-desde-hasta-ultimo = since { $desde } until the last data ({ $hora })
estado-sin-dato = no data
estado-sin-datos-router = No data from the router
estado-max-1h = 1 h peak: { $valor }
estado-ram-de = of { $total } MB
estado-clientes-sub = { $wifi } on WiFi · { $cable } wired
estado-bajada = Download
estado-subida = Upload
estado-carga = Load
estado-carga-1min = Load (1 min)
estado-ram-usada = RAM used
estado-clientes = Clients

## Charts
estado-historico = Over time
estado-intervalo = Chart range
estado-texto-historico = History ({ $rango }): latest value, minimum, average and maximum
estado-texto-historico-1min = History ({ $rango }): latest value, minimum, average and maximum of the 1-minute averages (the minimum and maximum are of those averages, not peaks)
estado-texto-historico-15min = History ({ $rango }): latest value, minimum, average and maximum of the 15-minute averages (the minimum and maximum are of those averages, not peaks)
estado-texto-col-dato = Metric
estado-texto-col-ultimo = Latest
estado-texto-col-minimo = Minimum
estado-texto-col-media = Average
estado-texto-col-maximo = Maximum
estado-texto-sin-muestras = No data in this interval
estado-trafico = Device traffic
estado-trafico-nota = What the devices on the wired and WiFi network send and receive. Includes traffic between devices plugged into different router ports.
estado-disponibilidad = Internet availability · { $rango }
estado-carga-router = Router load
estado-clientes-conectados = Connected clients
estado-rango-hora = last hour
estado-rango-dia = last 24 h
estado-rango-semana = last 7 days

## Tables
estado-cable = Wired
estado-wifi-abierta = Open
estado-wifi-owe = Encrypted open network (OWE)
estado-wifi-abierta-owe = Open, encrypted with OWE when the device can
estado-codigo = code { $codigo }

## Warnings
estado-cuando-hora = { $hora }
estado-cuando-fecha = { $fecha }
estado-aviso-sin-router = No connection to the router: { $error }
estado-aviso-sin-router-desde = No connection to the router since { $cuando }. The data shown is from that time.
estado-aviso-sin-router-desde-error = No connection to the router since { $cuando }: { $error }. The data shown is from that time.
estado-aviso-lentos = Client and WiFi data may be out of date.
estado-aviso-lentos-desde = Client and WiFi data may be out of date (last data: { $cuando }).
estado-internet-sin-detectar = Internet connection not detected. Choose it in Settings → Router connection.
estado-aviso-wps = WPS enabled on { $redes }: turn it off if you do not use it (the WPS PIN can be brute-forced).
estado-aviso-tr69 = Telefónica can manage the router remotely (TR-069).
estado-fibra = Fiber
estado-fibra-recibe = receives { $valor }
estado-fibra-emite = sends { $valor }
