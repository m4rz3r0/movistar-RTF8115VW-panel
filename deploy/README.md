# Instalación

Hay tres formas de instalar el panel. En todas, el panel escucha por HTTP sin
cifrar y se entra por un **proxy inverso con HTTPS** limitado a la red local
([`docs/proxy-tls.md`](../docs/proxy-tls.md)). La primera vez se termina en
el navegador, con el asistente de instalación
([`docs/operacion.md`](../docs/operacion.md#primera-instalación-el-asistente)).

| Forma | Para quién | Guía |
|---|---|---|
| Linux con systemd | Debian 12, Ubuntu 22.04, Raspberry Pi OS de 64 bits o posteriores (x86_64 y aarch64, glibc 2.35 o más). Usa las releases ya compiladas y tiene un actualizador opcional | [`linux/`](linux/README.md) |
| Podman o Docker (Compose) | cualquier equipo con contenedores. Incluye un proxy Caddy de ejemplo y un perfil de prueba con el router simulado | [`docker/`](docker/README.md) |
| Jail de FreeBSD | un servidor FreeBSD con jails. No compila: usa las releases ya compiladas | [`freebsd-jail/`](freebsd-jail/README.md) |

En `pruebas/` están las pruebas de Linux y de los contenedores. No tocan ningún
servidor.
