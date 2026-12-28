# Página de estado y avisos del sondeo.
estado-titulo = Gráficas
estado-sub = { $modelo } · firmware { $firmware } · datos de { LAS($hora) }
estado-error-actualizar = Los datos no se están actualizando. { $error }
estado-volver-a-entrar = Volver a entrar
estado-sin-configurar = El router no está configurado
estado-sin-configurar-sub = Configúralo en Ajustes → Conexión con el router.
estado-sin-conexion-router = No hay conexión con el router
estado-sin-datos-aun = Todavía no hay datos: no se ha podido leer el router.
estado-reintenta = Se sigue intentando. Esta página se actualiza cada 10 segundos.
estado-esperando = Esperando el primer dato del router…
estado-esperando-sub = La primera vez tarda unos segundos.
estado-avisos = Avisos
estado-indicadores = Indicadores

## Indicadores
estado-internet = Internet
estado-desconocido = Desconocido
estado-ultimo-dato = A { LAS($hora) }: { $valor }
estado-ip-publica = IP pública { $ip }
estado-sin-ip-publica = Sin IP pública
estado-sin-conexion-desde = Sin conexión desde hace
estado-tiempo-conexion = Tiempo de conexión
estado-router-encendido = Router encendido
estado-desde = desde el { $desde }
estado-desde-hasta-ultimo = desde el { $desde } hasta el último dato ({ $hora })
estado-sin-dato = sin datos
estado-sin-datos-router = Sin datos del router
estado-max-1h = máx. 1 h: { $valor }
estado-ram-de = de { $total } MB
estado-clientes-sub = { $wifi } por wifi · { $cable } por cable
estado-bajada = Bajada
estado-subida = Subida
estado-carga = Carga
estado-carga-1min = Carga (1 min)
estado-ram-usada = RAM usada
estado-clientes = Dispositivos

## Gráficos
estado-historico = Histórico
estado-intervalo = Intervalo de los gráficos
estado-texto-historico = Histórico ({ $rango }): último valor, mínimo, media y máximo
estado-texto-historico-1min = Histórico ({ $rango }): último valor, mínimo, media y máximo de las medias de cada minuto (el mínimo y el máximo son de esas medias, no picos)
estado-texto-historico-15min = Histórico ({ $rango }): último valor, mínimo, media y máximo de las medias de cada 15 minutos (el mínimo y el máximo son de esas medias, no picos)
estado-texto-col-dato = Dato
estado-texto-col-ultimo = Último
estado-texto-col-minimo = Mínimo
estado-texto-col-media = Media
estado-texto-col-maximo = Máximo
estado-texto-sin-muestras = Sin datos en este intervalo
estado-trafico = Tráfico de los dispositivos
estado-trafico-nota = Lo que envían y reciben los dispositivos de la red, por cable y por wifi. Incluye el tráfico entre dispositivos conectados a puertos distintos del router.
estado-disponibilidad = Disponibilidad de internet · { $rango }
estado-carga-router = Carga del router
estado-clientes-conectados = Dispositivos conectados
estado-rango-hora = última hora
estado-rango-dia = últimas 24 h
estado-rango-semana = últimos 7 días

## Tablas
estado-cable = Cable
estado-wifi-abierta = Abierta
estado-wifi-owe = Abierta cifrada (OWE)
estado-wifi-abierta-owe = Abierta, cifrada con OWE si el dispositivo puede
estado-codigo = código { $codigo }

## Avisos
estado-cuando-hora = { LAS($hora) }
estado-cuando-fecha = el { $fecha }
estado-aviso-sin-router = No hay conexión con el router: { $error }
estado-aviso-sin-router-desde = No hay conexión con el router desde { $cuando }. Los datos que ves son de esa hora.
estado-aviso-sin-router-desde-error = No hay conexión con el router desde { $cuando }: { $error }. Los datos que ves son de esa hora.
estado-aviso-lentos = Los datos de los dispositivos y de la wifi pueden ser antiguos.
estado-aviso-lentos-desde = Los datos de los dispositivos y de la wifi pueden ser antiguos (último dato: { $cuando }).
estado-internet-sin-detectar = No se ha detectado la conexión a internet. Elígela en Ajustes → Conexión con el router.
estado-aviso-wps = El WPS está activo en { $redes }. Si no lo usas, desactívalo: su PIN se puede adivinar a base de pruebas.
estado-aviso-tr69 = Telefónica puede cambiar los ajustes del router a distancia (TR-069).
estado-fibra = Fibra
estado-fibra-recibe = recibe { $valor }
estado-fibra-emite = emite { $valor }
