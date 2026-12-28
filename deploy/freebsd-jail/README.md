# Instalación en una jail de FreeBSD

El panel corre en una jail mínima (probado en FreeBSD 15.x): un solo programa,
su web y el servicio `routerpanel`. El servidor no compila nada. Se entra por un
proxy inverso con HTTPS ([`docs/proxy-tls.md`](../../docs/proxy-tls.md)).

En los ejemplos, que se ejecutan como root en el servidor, la jail se llama
`routerpanel`, su dirección es `192.0.2.20`, la del proxy `192.0.2.10` y el panel
es `https://panel.example`. Cámbialos por los tuyos.

## 1. La jail

```sh
j=/usr/local/jails/containers/routerpanel
mkdir -p $j/usr/share/keys
cp -Rp /usr/share/keys/pkgbase-15 $j/usr/share/keys/
pkg --rootdir $j install -r FreeBSD-base FreeBSD-set-minimal-jail
cp /etc/localtime $j/etc/
pw -R $j groupadd routerpanel -g 3159
pw -R $j useradd routerpanel -u 3159 -g routerpanel -d /nonexistent -s /usr/sbin/nologin
```

En `/etc/jail.conf`, además de lo común a tus jails:

```
routerpanel {
    ip4.addr = 192.0.2.20;
}
```

## 2. El panel

Cada [release](https://github.com/m4rz3r0/movistar-RTF8115VW-panel/releases) trae
`routerpanel-<versión>-x86_64-unknown-freebsd.tar.gz`, con cada fichero ya en su
sitio (`usr/local/…`), y `SHA256SUMS`:

```sh
v=v1.5.1
f=routerpanel-$v-x86_64-unknown-freebsd.tar.gz
u=https://github.com/m4rz3r0/movistar-RTF8115VW-panel/releases/download/$v
cd "$(mktemp -d)"
fetch $u/$f $u/SHA256SUMS
grep " $f\$" SHA256SUMS | sha256sum -c
tar -xpzf $f -C $j
```

Con `gh attestation verify $f --repo m4rz3r0/movistar-RTF8115VW-panel` se comprueba
además qué flujo y qué etiqueta lo compilaron.

## 3. La configuración

Va en el `rc.conf` de la jail:

```sh
sysrc -R $j routerpanel_enable=YES \
    routerpanel_origin=https://panel.example \
    routerpanel_listen=192.0.2.20:3000 \
    routerpanel_trusted_proxy=192.0.2.10
service jail start routerpanel
```

| Variable | Pasa al panel | Por defecto |
|---|---|---|
| `routerpanel_origin` | `RP_ORIGIN` | ninguno: sin ella el servicio no arranca y dice por qué |
| `routerpanel_listen` | `RP_LISTEN` | `127.0.0.1:3000` |
| `routerpanel_trusted_proxy` | `RP_TRUSTED_PROXY` | `127.0.0.1` |
| `routerpanel_install_nets` | `RP_INSTALL_NETS` | vacía |
| `routerpanel_router_url`, `_user`, `_secret` | `RP_ROUTER_URL`, `RP_ROUTER_USER`, `RP_ROUTER_SECRET`, solo si existe el fichero `_secret` (instalaciones anteriores al asistente) | `http://192.168.1.1`, `1234` y `/usr/local/etc/routerpanel/router.secret` |

Se termina en `https://panel.example/setup`, con el token de
`$j/var/db/routerpanel/instalar.token`
([el asistente](../../docs/operacion.md#primera-instalación-el-asistente)).

## 4. La red (pf)

Que al panel solo lleguen el proxy y la propia jail, y que la jail solo salga a la
web del router. La regla `nat`, antes de las demás; el resto, antes de
`block all`. Si administras el servidor a distancia, deja preparada la vuelta
atrás antes de cargar las reglas.

```
nat on em0 from 192.0.2.20 to any tag ROUTERPANEL -> (em0:0)

pass quick proto tcp from { 192.0.2.10 192.0.2.20 } to 192.0.2.20 port 3000
block quick proto tcp to 192.0.2.20 port 3000
pass out quick on em0 proto tcp to 192.168.1.1 port 80 tagged ROUTERPANEL
block quick tagged ROUTERPANEL
pass quick proto tcp from 192.0.2.20 to 192.168.1.1 port 80
block quick from 192.0.2.20 to ! 192.0.2.20
```

La etiqueta hace falta porque el filtro ve los paquetes ya traducidos, con la
dirección del servidor.

## Poner otra versión

Con una copia de la base de datos hecha
([`docs/operacion.md`](../../docs/operacion.md#la-clave-maestra-y-las-copias-de-seguridad)):

```sh
jexec routerpanel service routerpanel stop
rm -rf $j/usr/local/share/routerpanel/site
tar -xpzf $f -C $j
jexec routerpanel service routerpanel start
jexec routerpanel fetch -qo - http://192.0.2.20:3000/salud   # {"ok":true,…,"version":"X.Y.Z"}
```

La versión solo la dice a quien pregunta desde la propia jail. Para volver atrás se
hace lo mismo con la anterior; si la que quitas cambió la base de datos, pon antes
la copia.

Hasta la 1.3 las versiones iban en `/usr/local/routerpanel/releases`, con un enlace
`current`. Desde la 1.4 eso sobra: `rc.conf`, la base de datos y la clave siguen
valiendo como están.

## Qué hay en la jail

- `/usr/local/bin/routerpanel` y `/usr/local/share/routerpanel/site`: el programa y
  su web.
- `/var/db/routerpanel/panel.db`: la base de datos (usuarios, credenciales del
  router cifradas, historial y ajustes).
- `/usr/local/etc/routerpanel/history.key`: la clave maestra. La crea el panel. No la
  borres: sin ella no se pueden leer las credenciales guardadas.
- `/var/log/routerpanel.log`: el registro. Lo rota newsyslog.

La base del sistema se actualiza desde el servidor, porque la jail no sale a
Internet: `pkg --rootdir $j upgrade -r FreeBSD-base`.
