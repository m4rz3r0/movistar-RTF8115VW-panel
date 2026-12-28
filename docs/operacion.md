# Operación del panel

El día a día con el panel ya instalado; la instalación está en
[`deploy/README.md`](../deploy/README.md). Las órdenes de esta guía son para:

- **Linux**: [`deploy/linux/`](../deploy/linux/README.md) (systemd,
  `DynamicUser`), como root.
- **Podman o Docker**: [`deploy/docker/`](../deploy/docker/README.md), desde
  la raíz del repositorio; `compose` es
  `podman compose -f deploy/docker/compose.yaml` (o lo mismo con `docker`).
- **FreeBSD**: [`deploy/freebsd-jail/`](../deploy/freebsd-jail/README.md), en
  el servidor con `doas`; `<JAIL_PANEL>` es el nombre de la jail y
  `<JAILS_RAIZ>`, la carpeta de las jails.

| | Base de datos (`RP_DB`) | Clave maestra (`RP_HISTORY_KEY`) |
|---|---|---|
| Linux | `/var/lib/routerpanel/panel.db` | `/var/lib/routerpanel/history.key` (según `env.example`) |
| Podman o Docker | `/data/panel.db` (volumen `datos`) | `/data/history.key` |
| FreeBSD | `/var/db/routerpanel/panel.db` (en la jail) | `/usr/local/etc/routerpanel/history.key` (en la jail) |

Sin esas variables, el panel usa en Linux `/var/lib/routerpanel/panel.db` y
`/etc/routerpanel/history.key`; en FreeBSD, las de la tabla.

## Primera instalación: el asistente

Un panel sin usuarios solo sirve el asistente, en `/setup` bajo `RP_ORIGIN`
(cualquier otra página lleva allí):

1. **Token.** Al arrancar sin usuarios, el panel genera un token de un solo
   uso y lo escribe en `instalar.token` (permisos 600), junto a la base de
   datos. El registro solo dice dónde está:

   ```sh
   # Linux
   cat /var/lib/routerpanel/instalar.token
   # Podman o Docker
   compose exec panel cat /data/instalar.token
   # FreeBSD
   doas cat <JAILS_RAIZ>/<JAIL_PANEL>/var/db/routerpanel/instalar.token
   ```

   Si no puede escribir el fichero, el token sale en el registro. Si lo
   pierdes, reinicia el panel y tendrás uno nuevo. El asistente solo responde
   desde la red local o desde las redes de `RP_INSTALL_NETS`.
2. **Administrador.** Con el token, el usuario y la contraseña (mínimo 12
   caracteres) del primer usuario. Al crearlo se borra el token y queda la
   sesión abierta. Si más adelante pierdes el acceso, usa `panel user passwd`.
3. **Router.** Dirección de la web del router (de fábrica,
   `http://192.168.1.1`), usuario y contraseña. «Probar» entra, lee modelo y
   firmware y sale sin guardar. «Guardar y seguir» las guarda cifradas con la
   clave maestra, solo si entran. Con un firmware que no es de los probados,
   el panel queda en solo lectura hasta que lo confirmes en «Ajustes →
   Conexión con el router».
4. **Lectura inicial.** Lee todas las funciones de lectura y guarda cifrada
   la «foto de partida». Con eso termina: `/setup` responde 404.

Si el proceso se reinicia a medias, el asistente sigue donde se quedó (con un
token nuevo si aún no había administrador).

## Conexión con el router (`/router/connection`)

En **Ajustes → Conexión con el router** puedes comprobar los datos de acceso,
ver el firmware y revisar la red detectada. El campo de la contraseña
empieza vacío. Pulsa el ojo para verla. Si has cambiado de router o de
usuario, escribe la contraseña para esa conexión.

Solo se puede confirmar un firmware en un modelo compatible. Si habías
confirmado otra versión antes de instalar la 1.5.1, vuelve a confirmarla
para asociarla al modelo correcto.

## Usuarios y aspecto (`/panel`)

En Ajustes. Solo afecta al panel:

- **Panel**: idioma por defecto («El del navegador» si no se fija ninguno) y
  zona horaria.
- **Visualización** y **Tema**: modo de visualización (texto, gráfica o
  mixto) y colores. Cada usuario elige los suyos.
- **Usuarios**: alta, baja y cambio de contraseña.

Las operaciones delicadas (credenciales y contraseña del router, conexión a
internet, confirmar el firmware y todo lo de usuarios) piden otra vez la
contraseña del panel. Durante 5 minutos no se vuelve a pedir en esa sesión.
Mientras un cambio se aplica o se vigila, las credenciales del router no se
pueden cambiar ni quedan en la cola.

## Idioma

Español e inglés. El selector está en la cabecera (en el móvil, en el menú),
en el acceso y en el asistente, y guarda la elección en la cookie `rp_lang`
durante un año. Sin elección, manda el idioma por defecto de «Ajustes del
panel», luego el del navegador (`Accept-Language`) y, si no, español.

## Acceso y usuarios

- Se entra por `RP_ORIGIN`, a través del proxy con HTTPS y solo desde la red
  local ([`proxy-tls.md`](proxy-tls.md)), con un usuario del panel. Su
  contraseña no es la del router.
- La sesión caduca tras 30 minutos sin uso y, como mucho, a las 12 horas.
- Tras cada intento fallido, el panel hace esperar más (hasta 60 s) al
  dispositivo que falla: su IP, o su red /64 en IPv6. El freno es por
  dispositivo, no por usuario, así que nadie de la red puede dejar a otro sin
  entrar. La respuesta no dice si el usuario existe.

Los usuarios se gestionan en «Ajustes del panel» o con el binario:
`panel user add <usuario>` y `panel user passwd <usuario>` (este cierra todas
sus sesiones). Se ejecutan como el usuario del servicio, porque abren la base
de `RP_DB`, y piden la contraseña dos veces, sin eco (mínimo 12 caracteres):

```sh
# Linux (el mismo usuario dinámico y el mismo directorio que el servicio)
systemd-run --pty --wait --quiet -p DynamicUser=yes -p User=routerpanel \
    -p StateDirectory=routerpanel -E RP_DB=/var/lib/routerpanel/panel.db \
    /opt/routerpanel/current/panel user add <usuario>

# Podman o Docker
compose exec panel /opt/routerpanel/panel user add <usuario>

# FreeBSD
doas jexec -U routerpanel <JAIL_PANEL> env RP_DB=/var/db/routerpanel/panel.db \
    /usr/local/bin/routerpanel user add <usuario>
```

`user passwd` va igual. No hace falta reiniciar el servicio. Los usuarios
solo se borran desde «Ajustes del panel», y nunca el último.

## Cambiar la contraseña del router

Cambia la contraseña en la web del router. Los modelos actuales no admiten
ese cambio desde el panel. Para recuperar la conexión, sigue estos pasos.

1. Hasta el paso siguiente, el panel no podrá entrar (`"router":"error"` en
   `/health`).
2. En «Conexión con el router», escribe la nueva (y la dirección y el usuario
   si cambian), «Probar la conexión» y «Guardar los datos de acceso». No hace
   falta reiniciar nada.
3. Comprueba `/health` desde el equipo del panel o desde el proxy:

   ```sh
   curl -s http://127.0.0.1:3000/health   # la dirección de RP_LISTEN
   ```

`/health` responde `{"ok":true,"router":…}` sin preguntar al router: dice
cómo acabó la última comunicación del sondeo, que va cada 10 s. `router` es `ok` si
respondió hace menos de 2 minutos; `error` si no respondió, rechazó las
credenciales o hace más de eso; `pendiente` justo al arrancar, y
`sin_configurar` si aún no hay credenciales. Si da error, el registro del
panel tiene la causa. A quien pregunta desde el propio equipo, sin pasar por
el proxy, le dice además la versión.

La franja de disponibilidad de «Estado» apunta tres clases de corte: internet
caído (lo dice el router), el router sin responder (desde el segundo intento
fallido seguido del sondeo, contado desde el primero) y un reinicio del
router (su tiempo encendido vuelve a empezar), con la hora a la que arrancó.
El registro del panel anota «el sondeo no puede leer el router», «el sondeo
vuelve a leer el router tras N fallos» y «el router se ha reiniciado».

## La clave maestra y las copias de seguridad

`history.key` cifra las credenciales del router, los valores secretos del
historial y la foto de partida. La crea el panel al arrancar por primera vez.
No la borres ni la cambies: sin ella, el panel no puede usar las credenciales
guardadas ni deshacer los cambios ya hechos.

Una copia de seguridad lleva la base de datos (`panel.db` y, si existen,
`panel.db-wal` y `panel.db-shm`, con el servicio parado) y, **aparte**,
`history.key`. La base sin la clave no sirve, y las dos juntas descifran todo.

```sh
# Linux
systemctl stop routerpanel
cp -p /var/lib/routerpanel/panel.db* /ruta/de/la/copia/
systemctl start routerpanel
# Podman o Docker (si falta el -wal o el -shm, el error se puede ignorar)
compose stop panel
mkdir -p ./copia
for f in panel.db panel.db-wal panel.db-shm; do compose cp panel:/data/$f ./copia/; done
compose start panel
# FreeBSD
doas jexec <JAIL_PANEL> service routerpanel stop
doas cp -p <JAILS_RAIZ>/<JAIL_PANEL>/var/db/routerpanel/panel.db* /ruta/de/la/copia/
doas jexec <JAIL_PANEL> service routerpanel start
```

`history.key` se copia igual, desde la ruta de la tabla de arriba. Para
restaurar, con el servicio parado, deja la base y la clave en su sitio, del
usuario del servicio y con permisos 600.

## Registros

El panel escribe sus registros (arranque, errores con el router, cambios
aplicados y revertidos) en la salida de error, con el nivel de `RP_LOG` (por
defecto `info`). Nunca llevan la contraseña del router ni valores de campos
secretos.

```sh
# Linux
journalctl -u routerpanel -f
# Podman o Docker
compose logs -f panel
# FreeBSD (lo rota newsyslog)
doas tail -f <JAILS_RAIZ>/<JAIL_PANEL>/var/log/routerpanel.log
doas jexec <JAIL_PANEL> service routerpanel status
```

El actualizador de Linux escribe en su salida o, si lo lanza un temporizador,
en `journalctl -u routerpanel-actualizar`.

## Memoria

El panel usa el asignador de memoria del sistema: en FreeBSD, el de su libc
(jemalloc); en Linux, el de glibc. Se midió el 15-12-2026 contra el
simulador (binario release, 8 clientes con páginas y server functions
durante 90 s; Linux):

| Asignador | Peticiones/s | En reposo | Tras la carga | 2 min después |
|---|---|---|---|---|
| glibc | ~561 | 19 MB | 130 MB | 130 MB |
| glibc con `MALLOC_ARENA_MAX=2` | ~535 | 18 MB | 81 MB | 81 MB |
| mimalloc | ~560 | 39 MB | 127 MB | 164 MB |
| mimalloc (`secure`) | ~555 | 38 MB | 262 MB | 163 MB |

mimalloc no da más rendimiento y ocupa más memoria, así que no se usa (y
sería otra dependencia en C que compilar, también para FreeBSD). En Linux,
si la memoria importa más que el último 5 % de rendimiento (un panel de casa
casi siempre), puedes añadir `Environment=MALLOC_ARENA_MAX=2` al servicio de
systemd (`systemctl edit routerpanel`).

## Actualizar

Haz antes una copia de seguridad. El actualizador de Linux copia la base de
datos y vuelve solo a la versión anterior si la nueva no responde en `/salud`,
la misma respuesta que `/health` y que conocen todas las versiones.

- **Linux**: `routerpanel-actualizar` descarga la última release, comprueba su
  sha256 (y su firma de minisign si le das la clave) y la despliega. A mano:
  la release nueva en `releases/` y el enlace `current`
  ([`deploy/linux/`](../deploy/linux/README.md#actualizar)).
- **Podman o Docker**: trae la versión nueva del repositorio (`git pull` o la
  etiqueta que quieras) y ejecuta `compose up -d --build`.
- **FreeBSD**: la release nueva encima de la anterior, con el servicio parado
  ([`deploy/freebsd-jail/`](../deploy/freebsd-jail/README.md#poner-otra-versión)).

Para volver atrás a mano, pon la versión anterior (en Linux, el enlace
`current`) y, si la nueva cambió el esquema de la base de datos, recupera la
copia de antes de actualizar.
