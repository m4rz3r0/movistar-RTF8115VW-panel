# Development

[Back to overview](../README.en.md)

## Configuration (`RP_*`)

The panel's environment variables (`crates/panel/src/config.rs`):

| Variable | Default | What it is |
|---|---|---|
| `RP_ORIGIN` | none: **required** | the panel's address as the browser writes it (`https://panel.home.arpa`); several, separated by commas |
| `RP_LISTEN` | `127.0.0.1:3000` | address and port to listen on (HTTP, behind the proxy) |
| `RP_TRUSTED_PROXY` | `127.0.0.1` | IPs or networks of the proxies trusted for `X-Forwarded-For`, separated by commas |
| `RP_DB` | Linux: `/var/lib/routerpanel/panel.db`; FreeBSD: `/var/db/routerpanel/panel.db` | SQLite database (users, encrypted credentials, history) |
| `RP_HISTORY_KEY` | Linux: `/etc/routerpanel/history.key`; FreeBSD: `/usr/local/etc/routerpanel/history.key` | the key that encrypts credentials and secrets; the panel creates it |
| `RP_INSTALL_NETS` | empty | networks, besides the local one, the setup wizard answers to |
| `RP_LOG` | `info` | log level (`tracing`'s `EnvFilter` syntax) |
| `RP_ROUTER_URL`, `RP_ROUTER_USER`, `RP_ROUTER_SECRET` | empty | only for installs older than the wizard: imported once into the database. All three or none |

If you start the binary by hand, Leptos also needs `LEPTOS_SITE_ROOT` (the
`site/` folder), `LEPTOS_SITE_PKG_DIR=pkg`, `LEPTOS_OUTPUT_NAME=panel` and
`LEPTOS_SITE_ADDR` (same as `RP_LISTEN`). The installation guides already
set them.

## Building

- Rust, at the version in [`rust-toolchain.toml`](../rust-toolchain.toml).
  `rustup` installs it on its own, with the `wasm32-unknown-unknown` target.
- `cargo-leptos` 0.3.11: `cargo install --locked cargo-leptos --version 0.3.11`.
- `wasm-bindgen-cli`, at the same version as `wasm-bindgen` in
  `Cargo.lock`: `cargo install --locked wasm-bindgen-cli --version <version>`.
- `binaryen` (`wasm-opt`), from your system's package manager.

```sh
cargo leptos build --release   # target/release/panel and target/site/
```

## Development without a router

`router-sim` simulates the router with captured, sanitised responses
(`crates/hgu/fixtures`).

```sh
cargo run -p router-sim      # on 127.0.0.1:8081, user and password "sim"
mkdir -p /tmp/panel
RP_LISTEN=127.0.0.1:3000 RP_DB=/tmp/panel/panel.db RP_HISTORY_KEY=/tmp/panel/history.key \
RP_TRUSTED_PROXY=127.0.0.1 RP_ORIGIN=http://localhost:3000 cargo leptos watch
```

Open `http://localhost:3000`, not `127.0.0.1`. The session cookie is
`Secure`, and browsers only accept it without HTTPS on `localhost`. With no
users, the panel opens the setup wizard (`/setup`). The token is in
`/tmp/panel/instalar.token` and the router is `http://127.0.0.1:8081`.

## Layout

| Path | What it is |
|---|---|
| `crates/hgu` | router client: session, reads and writes (one at a time, 150 ms apart) and network detection; sanitised captures in `fixtures/` |
| `crates/ajustes` | Settings catalogue (`ajustes/<topic>.toml`): fields, items and the router functions each setting reads and writes |
| `crates/catalogo` | reviewed function catalogue (`funciones.toml`) and masked secrets (`secretos.toml`) |
| `crates/panel` | server and web app (SSR and hydration), setup wizard, authentication, polling, watched changes, history and settings; the `panel user add` and `panel user passwd` commands |
| `crates/i18n` | interface strings in Spanish and English (Fluent) |
| `crates/router-sim` | simulated router for tests and development |
| `tools/gen-catalogo` | generates the catalogue draft and [`docs/api.md`](../docs/api.md) |
| `tools/comprobar-publicacion` | checks that no personal or home-network data gets published |
| `deploy/` | the installation methods |
| `docs/` | the router API, the panel's functions, day-to-day operation and the proxy |

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p panel --all-targets --no-default-features -- -D warnings
cargo clippy -p panel --lib --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings
cargo nextest run --workspace   # or cargo test, slower
cargo test --doc --workspace    # nextest does not run doctests
cargo audit && cargo deny check
: > supply-chain/imports.lock; cargo vet   # cargo install --locked cargo-vet@0.10.5
cargo run -q -p comprobar-publicacion -- --arbol . --sin-locales
```

Supply chain: everything builds with the repository's `Cargo.lock`
(`--locked`; an out-of-date lock is an error). `cargo audit` and
`cargo deny` look for security advisories and yanked versions; `cargo deny`
also limits licences and sources and only lets the dependencies on its
list have a `build.rs` (`deny.toml`). `cargo vet` requires every
dependency to be audited (the public audits of Google, Mozilla and others
are imported) or on its exemption list (`supply-chain/`). The cross image
is pinned by digest (`Cross.toml`), the CI actions by commit, and releases
carry build provenance attestations (and a minisign signature if
configured).

What it looks like is checked by looking at the panel with the simulated router
("Developing without a router"), on a phone and on the desktop. With
`RP_E2E_HABILITAR_TODO=1`, the debug binary also lets you write to the
simulator what hasn't been verified on a real router.

## Contributing

Before your first `git push`, turn on the hook that checks what you push:

```sh
git config core.hooksPath tools/hooks
git config routerpanel.sinListas true   # unless you are the maintainer
```

The hook runs `comprobar-publicacion` on everything that goes out: it looks
for MACs, IPs and domains that are not documentation ones and, in the
maintainer's clone, for the maintainer's local lists of personal data, which
are not in the repository. The second line turns those lists off in your clone.

Use documentation addresses in examples and tests (`192.0.2.x`,
`*.example`, `*.home.arpa`). Router captures are sanitised with
`tools/sanear-fixtures.sh`.
