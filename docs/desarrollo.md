# Desarrollo

[Volver a la guía](../README.md)

## Configuración (`RP_*`)

Variables de entorno del panel (`crates/panel/src/config.rs`):

| Variable | Por defecto | Qué es |
|---|---|---|
| `RP_ORIGIN` | ninguno: **obligatoria** | la dirección del panel tal como la escribe el navegador (`https://panel.home.arpa`); si hay varias, separadas por comas |
| `RP_LISTEN` | `127.0.0.1:3000` | dirección y puerto donde escucha (HTTP, detrás del proxy) |
| `RP_TRUSTED_PROXY` | `127.0.0.1` | IP o redes de los proxies de confianza para `X-Forwarded-For`, separadas por comas |
| `RP_DB` | Linux: `/var/lib/routerpanel/panel.db`; FreeBSD: `/var/db/routerpanel/panel.db` | base de datos SQLite (usuarios, credenciales cifradas, historial) |
| `RP_HISTORY_KEY` | Linux: `/etc/routerpanel/history.key`; FreeBSD: `/usr/local/etc/routerpanel/history.key` | la clave que cifra las credenciales y los secretos; la crea el panel |
| `RP_INSTALL_NETS` | vacía | redes, además de la local, desde las que responde el asistente de instalación |
| `RP_LOG` | `info` | nivel de los registros (sintaxis de `EnvFilter` de `tracing`) |
| `RP_ROUTER_URL`, `RP_ROUTER_USER`, `RP_ROUTER_SECRET` | vacías | solo para instalaciones anteriores al asistente: se importan una vez a la base de datos. Van las tres o ninguna |

Si lanzas el binario a mano, hacen falta además las de Leptos:
`LEPTOS_SITE_ROOT` (la carpeta `site/`), `LEPTOS_SITE_PKG_DIR=pkg`,
`LEPTOS_OUTPUT_NAME=panel` y `LEPTOS_SITE_ADDR` (igual que `RP_LISTEN`). Las
guías de instalación ya las ponen.

## Compilar

- Rust, en la versión de [`rust-toolchain.toml`](../rust-toolchain.toml).
  `rustup` la instala sola, con el objetivo `wasm32-unknown-unknown`.
- `cargo-leptos` 0.3.11: `cargo install --locked cargo-leptos --version 0.3.11`.
- `wasm-bindgen-cli`, en la misma versión que `wasm-bindgen` en
  `Cargo.lock`: `cargo install --locked wasm-bindgen-cli --version <versión>`.
- `binaryen` (`wasm-opt`), del gestor de paquetes del sistema.

```sh
cargo leptos build --release   # target/release/panel y target/site/
```

## Desarrollo sin router

`router-sim` simula el router con respuestas capturadas y saneadas
(`crates/hgu/fixtures`).

```sh
cargo run -p router-sim      # en 127.0.0.1:8081, usuario y contraseña «sim»
mkdir -p /tmp/panel
RP_LISTEN=127.0.0.1:3000 RP_DB=/tmp/panel/panel.db RP_HISTORY_KEY=/tmp/panel/history.key \
RP_TRUSTED_PROXY=127.0.0.1 RP_ORIGIN=http://localhost:3000 cargo leptos watch
```

Entra por `http://localhost:3000`, no por `127.0.0.1`. La cookie de sesión
es `Secure`, y el navegador solo la acepta sin HTTPS en `localhost`. Sin
usuarios, el panel abre el asistente (`/setup`). El token está en
`/tmp/panel/instalar.token` y el router es `http://127.0.0.1:8081`.

## Estructura

| Ruta | Qué es |
|---|---|
| `crates/hgu` | cliente del router: sesión, lecturas y escrituras (de una en una, con 150 ms entre peticiones) y detección de la red; capturas saneadas en `fixtures/` |
| `crates/ajustes` | catálogo de Ajustes (`ajustes/<tema>.toml`): campos, elementos y funciones del router que lee y escribe cada ajuste |
| `crates/catalogo` | catálogo revisado de funciones (`funciones.toml`) y secretos que se censuran (`secretos.toml`) |
| `crates/panel` | servidor y web (SSR e hidratación), asistente, autenticación, sondeo, cambios vigilados, historial y ajustes; las órdenes `panel user add` y `panel user passwd` |
| `crates/i18n` | textos de la interfaz en español e inglés (Fluent) |
| `crates/router-sim` | router simulado para pruebas y desarrollo |
| `tools/gen-catalogo` | genera el borrador del catálogo y [`docs/api.md`](../docs/api.md) |
| `tools/comprobar-publicacion` | revisa que no se publiquen datos personales ni de la red propia |
| `deploy/` | las formas de instalación |
| `docs/` | la API del router, las funciones del panel, el día a día y el proxy |

## Comprobaciones

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p panel --all-targets --no-default-features -- -D warnings
cargo clippy -p panel --lib --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings
cargo nextest run --workspace   # o cargo test, más despacio
cargo test --doc --workspace    # nextest no pasa los doctests
cargo audit && cargo deny check
: > supply-chain/imports.lock; cargo vet   # cargo install --locked cargo-vet@0.10.5
cargo run -q -p comprobar-publicacion -- --arbol . --sin-locales
```

Cadena de suministro: todo se compila con el `Cargo.lock` del repositorio
(`--locked`; un lock que no está al día es un error). `cargo audit` y
`cargo deny` buscan avisos de seguridad y versiones retiradas; `cargo deny`
además limita licencias y orígenes y solo deja tener `build.rs` a las
dependencias de su lista (`deny.toml`). `cargo vet` exige que cada
dependencia esté auditada (se importan las auditorías públicas de Google,
Mozilla y otros) o en su lista de excepciones (`supply-chain/`). La imagen
de cross va fijada por su digest (`Cross.toml`), las acciones de la CI por
su commit, y las releases llevan atestación de procedencia (y firma de
minisign si se configura).

Lo visual se comprueba mirando el panel con el router simulado («Desarrollo
sin router»), en el móvil y en el escritorio. Con
`RP_E2E_HABILITAR_TODO=1`, el binario de depuración deja escribir en el
simulador también lo que no está comprobado en un router real.

## Contribuir

Antes del primer `git push`, activa el gancho que revisa lo que se sube:

```sh
git config core.hooksPath tools/hooks
git config routerpanel.sinListas true   # si no eres el mantenedor
```

El gancho pasa `comprobar-publicacion` por todo lo que sale: busca MAC, IP y
dominios que no sean de documentación y, en el clon del mantenedor, sus
listas locales de datos propios, que no están en el repositorio. La segunda
línea desactiva esas listas en tu clon.

En ejemplos y pruebas usa direcciones de documentación (`192.0.2.x`,
`*.example`, `*.home.arpa`). Las capturas del router se sanean con
`tools/sanear-fixtures.sh`.
