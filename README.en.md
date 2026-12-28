# Askey router panel for Movistar and O2 in Spain

[Español](README.md) · [Installation](deploy/README.md) · [User guide](docs/operacion.md) · [Changelog](CHANGELOG.md)

Check your fibre connection, see which devices are online and manage Wi-Fi and port forwarding from a phone or computer. The panel runs on your local network and connects to the router's web interface.

## Supported routers

Check the model on the router label. The setup wizard also checks the firmware.

| Askey model | Tested firmware | Settings you can change |
|---|---|---|
| **RTF8115VW** | `ES_g14.17_RTF_TEF001_V9.17_V034` | Wi-Fi, guest networks, WPS, port forwarding, DHCP reservations, DNS, IPv6 and firewall rules. See the [full list](docs/funciones-del-panel.md#qué-escribe-el-panel). |
| **RTF8316VW** (Wi-Fi 7) | `GL_g1.18_R8316_V2.19` | Only port forwarding, UPnP, ALGs, DNS relay, time, logging and port mirroring. **Wi-Fi settings are read-only.** |

A listed model with different firmware starts in **read-only mode**. Once you have verified compatibility, you can confirm the firmware under *Router connection*. The limits for that model still apply. Other models are untested and cannot be changed through the panel.

![Home with connection status and connected devices](docs/capturas/casa-escritorio.png)

## Features

- **Home** shows connected devices and recent outages. Give devices friendly names and share Wi-Fi with a QR code.
- **Slow?** measures the connection between your device and the panel to help track down local network problems.
- **Wi-Fi and Ports** show your networks and access rules. Choose a device and service to forward a port.
- **Charts** show traffic, load, memory and outages over an hour, a day or a week.
- **Settings** shows which changes your router supports. Review changes before saving and undo reversible changes from the history.

The panel has its own user accounts, light and dark themes and a choice of English or Spanish. Screenshots use simulated data.

<details>
<summary>Mobile views and charts</summary>

<p>
  <img src="docs/capturas/casa-movil.png" width="30%" alt="Mobile dashboard">
  <img src="docs/capturas/va-lento.png" width="30%" alt="Connection test">
  <img src="docs/capturas/abrir-puerto.png" width="30%" alt="Port forwarding">
</p>

![Traffic and resource usage](docs/capturas/graficas-escritorio.png)

</details>

## Get started

1. Choose [Docker or Podman](deploy/docker/README.md), [Linux with systemd](deploy/linux/README.md) or [a FreeBSD jail](deploy/freebsd-jail/README.md).
2. Set up [HTTPS with a reverse proxy](docs/proxy-tls.md) and restrict access to your local network. The Compose example includes Caddy.
3. Open `/setup`. The one-time code is in `instalar.token` next to the database. Create a panel account and enter the router credentials.

To try the panel without a router, use the [Compose test profile](deploy/docker/README.md). Enter `http://router-sim:8081` for the router and `sim` for both simulator credentials.

## Before changing settings

The panel monitors changes that could disrupt connectivity and attempts to roll them back if a check fails. Some problems only show up later, for example when a device renews its DHCP lease. Keep a [backup](docs/operacion.md#la-clave-maestra-y-las-copias-de-seguridad).

Change the router administrator password in its own web interface, then update the saved credentials under *Router connection*.

## Development

[Configuration, builds and tests](docs/development.md) · [Panel functions](docs/funciones-del-panel.md) · [Router API](docs/api.md)

When reporting issues, include the model, firmware and steps to reproduce. Remove names, IP and MAC addresses, serial numbers, passwords and QR codes. Do not attach configuration backups.

Independent project, unaffiliated with Telefónica, Movistar, O2 or Askey. [MIT licence](LICENSE) · [Legal notice](AVISO-LEGAL.md)
