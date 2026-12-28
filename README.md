# Panel para routers Askey de Movistar y O2

[English](README.en.md) · [Instalación](deploy/README.md) · [Guía de uso](docs/operacion.md) · [Cambios](CHANGELOG.md)

Consulta el estado de la fibra, averigua qué dispositivos están conectados y gestiona la wifi y los puertos desde el móvil o el ordenador. El panel se instala en tu red y se comunica con la web del router.

## ¿Funciona con mi router?

Mira el modelo en la etiqueta del router. El asistente comprueba también la versión de firmware.

| Modelo Askey | Firmware probado | Qué puedes cambiar |
|---|---|---|
| **RTF8115VW** | `ES_g14.17_RTF_TEF001_V9.17_V034` | Wifi e invitados, WPS, puertos, reservas DHCP, DNS, IPv6 y reglas del cortafuegos, entre otros [ajustes comprobados](docs/funciones-del-panel.md#qué-escribe-el-panel). |
| **RTF8316VW** (wifi 7) | `GL_g1.18_R8316_V2.19` | Solo puertos, UPnP, ALG, relé DNS, hora, registro y copia del tráfico a otro puerto. **Los ajustes de wifi son de solo lectura.** |

Si tu modelo está en la tabla pero el firmware es distinto, empiezas en **solo lectura**. Si has verificado que funciona, puedes confirmar esa versión en *Conexión con el router*. Seguirán vigentes los límites del modelo. Otros modelos no están probados y no admiten cambios.

![Vista de Casa con el estado de internet, la fibra y los dispositivos conectados](docs/capturas/casa-escritorio.png)

## Qué puedes hacer

- **Casa** muestra quién está conectado y cuándo se cortó internet. Puedes poner nombre a cada equipo y compartir la wifi con un código QR.
- **¿Va lento?** mide la conexión entre tu dispositivo y el panel. Te ayuda a distinguir un fallo de la red local de un problema de acceso a internet.
- **Wifi y puertos** reúnen las redes, los dispositivos y las reglas de acceso. Para abrir un puerto, elige el equipo y el servicio.
- **Gráficas** permite consultar el tráfico, la carga, la memoria y los cortes de la última hora, el último día o la última semana.
- **Ajustes** muestra qué puedes modificar en tu modelo. Antes de guardar, revisa los cambios. En el historial puedes consultar lo ocurrido y deshacer los cambios reversibles.

El panel tiene cuentas propias, temas claro y oscuro e interfaz en español e inglés. Las capturas usan datos ficticios del simulador.

<details>
<summary>Ver la pantalla del móvil y las gráficas</summary>

<p>
  <img src="docs/capturas/casa-movil.png" width="30%" alt="Casa en un móvil">
  <img src="docs/capturas/va-lento.png" width="30%" alt="Diagnóstico de velocidad">
  <img src="docs/capturas/abrir-puerto.png" width="30%" alt="Formulario de apertura de un puerto">
</p>

![Gráficas de tráfico, memoria y cortes](docs/capturas/graficas-escritorio.png)

</details>

## Cómo empezar

1. Elige [Docker o Podman](deploy/docker/README.md), [Linux con systemd](deploy/linux/README.md) o [FreeBSD en una jail](deploy/freebsd-jail/README.md).
2. Configura [HTTPS con un proxy inverso](docs/proxy-tls.md) y limita el acceso a tu red local. El ejemplo de Compose incluye Caddy.
3. Abre `/setup` y sigue el [asistente](docs/operacion.md#primera-instalación-el-asistente). El código de un solo uso está en `instalar.token`, junto a la base de datos. Crea una cuenta para el panel y conecta el router.

**¿Prefieres probarlo primero?** El [perfil de prueba de Compose](deploy/docker/README.md) incluye un simulador. Usa `http://router-sim:8081` como dirección del router y `sim` como usuario y contraseña del simulador.

## Antes de cambiar la configuración

El panel vigila los cambios que podrían dejarte sin conexión e intenta revertirlos si detecta un fallo. Algunos problemas, como un DNS incorrecto que los dispositivos reciben al renovar su dirección, pueden aparecer más tarde. Guarda una [copia de seguridad](docs/operacion.md#la-clave-maestra-y-las-copias-de-seguridad).

Para cambiar la contraseña de administración, usa la web del router y [actualiza los datos guardados en el panel](docs/operacion.md#cambiar-la-contraseña-del-router).

## Desarrollo

[Configuración, compilación y pruebas](docs/desarrollo.md) · [Funciones del panel](docs/funciones-del-panel.md) · [API del router](docs/api.md)

Si informas de un fallo, indica el modelo, el firmware y los pasos para reproducirlo. Oculta nombres, direcciones IP y MAC, números de serie, contraseñas y códigos QR. Evita adjuntar copias de configuración.

Proyecto independiente de Telefónica, Movistar, O2 y Askey. [Licencia MIT](LICENSE) · [Aviso legal](AVISO-LEGAL.md)
