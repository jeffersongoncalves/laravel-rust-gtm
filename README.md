![Laravel Rust Gtm](banners/laravel-rust-gtm.png)

# Laravel Rust Gtm

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-gtm?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-gtm/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-gtm/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-gtm/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-gtm?style=flat-square)](LICENSE.md)

[Google Tag Manager snippets](https://tagmanager.google.com) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-gtm](https://github.com/jeffersongoncalves/laravel-gtm). The settings live in the same `settings` rows (group `gtm`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-gtm = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_gtm::GtmSettings;

laravel_rust_settings::save(&GtmSettings { gtm_id: "GTM-ABC1234".into() }).await?;

let head = laravel_rust_gtm::render().await?; // in <head>
let body = laravel_rust_gtm::render_body().await?; // right after <body>
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

The `<noscript>` iframe can't wait for consent: leave `render_body` out when a cookie banner holds GTM until the visitor agrees, as the PHP package does.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `gtm_id` | `""` | Container ID, `GTM-XXXXXXX`. Anything else renders nothing. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
