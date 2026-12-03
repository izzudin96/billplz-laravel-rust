# AGENTS.md

Project instructions for `billplz-laravel-rust`.

## What this is

A Rust port of `izzudin96/billplz-laravel`. It is a library crate, not an app.
The core is framework-agnostic; the `laravel` feature adds a service provider
for Laravel Rust.

## Scope

- Bills live under Billplz `v3` only.
- `v4` adds collections, Webhook Rank, payment gateways, receipt delivery.
- `v5`/`v6` are payouts and auto-deduct, not payment collection. Do not add
  them to the core client without a concrete requirement.
- Do not "upgrade" Bill endpoints to v4. The API does not define them there.

## Layout

- `src/client.rs` — HTTP client and endpoint methods.
- `src/dto.rs` — typed requests/responses; unknown fields go in `extra`.
- `src/signature.rs` — HMAC-SHA256 callbacks and HMAC-SHA512 V5/V6 checksums.
- `src/config.rs` — configuration and API version.
- `src/laravel.rs` — optional service provider (feature `laravel`).
- `tests/` — wiremock HTTP tests and fixed signature vectors.

## Conventions

- Async everywhere; do not add a blocking client.
- Fail fast: validate inputs and required config, return `Error`, never invent
  fallbacks for missing data.
- Keep request fields in a `HashMap` only at the HTTP boundary; public APIs take
  typed structs.
- Preserve Billplz field order in signature source strings.
- New endpoints need a wiremock test that asserts the path and at least one
  form field.
- Signature changes need a fixed vector, not a value recomputed in the test.

## Verify

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --features laravel
```
