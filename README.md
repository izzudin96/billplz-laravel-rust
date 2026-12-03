# billplz-laravel-rust

A typed Billplz client for Rust, with first-class [Laravel Rust](https://laravel.com/rust) integration.

It is a port of [`izzudin96/billplz-laravel`](https://github.com/izzudin96/billplz-laravel): DTOs instead of array keys, signature verification built in, and a client that is async because Laravel Rust is async.

```rust
let client = Client::new(
    Config::new("your-api-key").with_collection_id("your-collection-id"),
)?;

let bill = client
    .create_bill(&CreateBill::new(
        "user@example.com",
        "User Name",
        25900,                            // RM259.00 in sen
        "https://example.com/webhook",
        "Order REF-001",
    ))
    .await?;

// Send the customer to bill.url
```

## Where to focus: v3, v4, v5, or v6?

Bills are only documented under **v3**. v4, v5, and v6 are not newer bills — they are different products:

| Version | Covers | Status here |
| --- | --- | --- |
| **v3** | Bills, transactions, collections, payment methods, FPX banks | Implemented |
| **v4** | Collections (two split recipients), Webhook Rank, Payment Gateways, receipt delivery | Implemented |
| **v5** | Payment Orders (money **out**) and Agreement / Auto-Deduct (card tokenization) | Checksum signing only |
| **v6** | Payment Orders with DuitNow; beta, selected merchants only | Checksum signing only |

**Decision:** a payment-collection client should focus on **v3 bills + v4 collections**. That is the whole "collect money from a customer" surface, and it is what this crate ships. V5/V6 are payouts and recurring card charges: add them only when you actually disburse money or charge saved cards. See [Roadmap](#roadmap).

Two details worth knowing:

- Billplz froze v3 but still runs it, and the bill endpoints exist only there.
- V5/V6 are not an upgrade path from v3. Every V5/V6 request needs `epoch` + `checksum` (HMAC-SHA512), and Payment Order balances do not move between versions.

## Install

```toml
[dependencies]
billplz-laravel = "0.1"
```

For the Laravel service provider and config section:

```toml
billplz-laravel = { version = "0.1", features = ["laravel"] }
```

The core crate builds on Rust 1.85. The optional `laravel` feature follows
`laravel-rust`, which currently needs a newer toolchain (1.99+).

## Usage

### Create and read a bill

```rust
use billplz_laravel::{Client, Config, CreateBill};

let client = Client::new(
    Config::new(env!("BILLPLZ_API_KEY"))
        .with_collection_id(env!("BILLPLZ_COLLECTION_ID"))
        .with_sandbox(true),
)?;

let bill = client
    .create_bill(
        &CreateBill::new(
            "user@example.com",
            "User Name",
            25900,
            "https://example.com/webhook",
            "Booking BK-10021",
        )
        .mobile("60123456789")
        .due_at("2026-06-01")
        .reference("Booking Ref", "BK-10021")
        .redirect_url("https://example.com/callback"),
    )
    .await?;

let latest = client.get_bill(&bill.id.unwrap()).await?;
assert_eq!(latest.state.as_deref(), Some("due"));
```

### Webhook (strict)

```rust
use std::collections::HashMap;

let fields: HashMap<String, String> = request.form().await?;

match client.verify_webhook(&fields) {
    Ok(payload) if payload.paid == Some(true) => mark_paid(&payload),
    Ok(_) => {}
    Err(error) => return Err(error.into()), // 403 for the caller
}
```

### Redirect (best effort)

```rust
let query_string = request.uri().query().unwrap_or_default();
let values = RedirectPayload::from_query(query_string);

if let Some(payload) = client.parse_redirect(&values) {
    // signature_valid is Some(true), Some(false), or None when no key is set
}
```

`parse_redirect` returns `None` only when `id` is missing. A bad signature keeps the payload and sets `signature_valid = Some(false)`.

### Collections and v4 settings

```rust
let collection = client
    .create_collection(&CreateCollection::new("September tuition"))
    .await?;

let rank = client.get_webhook_rank().await?;
let gateways = client.get_payment_gateways().await?;
```

## Laravel Rust

Register the provider in `src/app.rs`:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(billplz_laravel::laravel::BillplzServiceProvider);
    })
```

Inject the client into a handler:

```rust
use billplz_laravel::{Client, CreateBill};
use laravel::container::Inject;

pub async fn checkout(client: Inject<Client>) -> Result<(), billplz_laravel::Error> {
    let bill = client
        .create_bill(&CreateBill::new(/* ... */))
        .await?;

    Ok(())
}
```

The provider registers `Client` as a singleton, reads the same environment names as the PHP package, and fails at boot when `BILLPLZ_API_KEY` is missing.

| Variable | Default |
| --- | --- |
| `BILLPLZ_API_KEY` | required |
| `BILLPLZ_X_SIGNATURE` | none (signature checks skipped) |
| `BILLPLZ_COLLECTION_ID` | none |
| `BILLPLZ_SANDBOX` | `false` |
| `BILLPLZ_VERSION` | `v3` |
| `BILLPLZ_TIMEOUT_SECONDS` | `10` |
| `BILLPLZ_RETRY_TIMES` | `1` |
| `BILLPLZ_RETRY_SLEEP_MS` | `200` |
| `BILLPLZ_USER_AGENT` | `billplz-laravel-rust/<version>` |

Applications can override any field after the provider runs:

```rust
config.section_mut::<billplz_laravel::laravel::BillplzConfig>().sandbox = false;
```

## What is implemented

- [x] Create, get, delete bills
- [x] Bill transaction index (paging + status filter)
- [x] Create, get, list, activate, deactivate collections
- [x] Get and update payment methods
- [x] FPX banks, v4 payment gateways, v4 Webhook Rank
- [x] v4 customer receipt delivery status / activate / deactivate / global
- [x] Strict and best-effort webhook + redirect parsing
- [x] X Signature verification (HMAC-SHA256)
- [x] V5/V6 checksum signing (HMAC-SHA512), validated against Billplz's own example
- [x] Typed DTOs with unknown fields preserved
- [x] Laravel service provider, config section, boot check

Deliberately not implemented yet:

- Payment Orders (v5/v6) and Agreement / Auto-Deduct (v5)
- Multipart collection logo upload

## Behaviour notes

- Amounts are integers in sen, exactly as Billplz expects.
- `mobile` is normalised to digits and a leading `+`, matching the PHP package.
- Requests retry on connection errors, timeouts, `429`, and `5xx`.
- Unknown response fields are kept in `extra` and survive serialisation.
- Billplz error bodies (`error.type`, `error.message`) become `Error::Api { status, kind, message }`.
- Signature verification uses the field order Billplz signs, not a naive alphabetical sort.

## Testing

```bash
cargo test
cargo test --features laravel
cargo clippy --all-targets --all-features
```

The HTTP tests run against a local `wiremock` server, so no Billplz credentials are needed. Signature tests use fixed vectors generated from the PHP package's algorithm plus Billplz's published checksum example.

## Roadmap

1. **V5 Agreement / Auto-Deduct** — the highest-value next step if you need recurring charges. Requires only the checksum helper that already ships here.
2. **V5 Payment Orders** — payouts to bank accounts. Add when you disburse money; check the Payment Order Limit first.
3. **V6 Payment Orders** — DuitNow payouts, beta and gated by Billplz support. Treat it as a separate module, not a replacement for v5.

## License

MIT
