use std::collections::HashMap;

use billplz_laravel::{Client, Config, Error, RedirectPayload};

fn client() -> Client {
    Client::new(
        Config::new("test-key")
            .with_collection_id("collection-123")
            .with_x_signature_key("test-signature-key"),
    )
    .expect("client")
}

fn redirect_values() -> HashMap<String, String> {
    HashMap::from([
        ("id".into(), "bill-1".into()),
        ("paid_at".into(), "2026-01-01 00:00:00".into()),
        ("paid".into(), "true".into()),
        ("transaction_id".into(), "txn-1".into()),
        ("transaction_status".into(), "completed".into()),
    ])
}

fn webhook_values() -> HashMap<String, String> {
    HashMap::from([
        ("id".into(), "bill-1".into()),
        ("amount".into(), "100".into()),
        ("collection_id".into(), "collection-123".into()),
        ("paid".into(), "true".into()),
        ("paid_at".into(), "2026-01-01 00:00:00".into()),
        ("state".into(), "paid".into()),
        ("transaction_id".into(), "txn-1".into()),
        ("transaction_status".into(), "completed".into()),
        ("url".into(), "https://billplz.test/bills/bill-1".into()),
    ])
}

#[test]
fn redirect_signature_matches_php_fixture() {
    let mut values = redirect_values();
    values.insert(
        "x_signature".into(),
        "840390198a557a5759eacfccf2e416ca413a39644610f034fa050beee33a7816".into(),
    );

    let payload = client().verify_redirect(&values).expect("valid signature");

    assert_eq!(payload.id.as_deref(), Some("bill-1"));
    assert_eq!(payload.paid, Some(true));
    assert_eq!(payload.signature_valid, Some(true));
}

#[test]
fn verify_redirect_rejects_a_bad_signature() {
    let mut values = redirect_values();
    values.insert("x_signature".into(), "invalid".into());

    let error = client().verify_redirect(&values).unwrap_err();

    assert!(matches!(error, Error::Signature(_)));
}

#[test]
fn parse_redirect_keeps_payload_and_reports_bad_signature() {
    let mut values = redirect_values();
    values.insert("x_signature".into(), "invalid".into());

    let payload = client().parse_redirect(&values).expect("payload");

    assert_eq!(payload.id.as_deref(), Some("bill-1"));
    assert_eq!(payload.paid, Some(true));
    assert_eq!(payload.signature_valid, Some(false));
}

#[test]
fn redirect_query_parsing_handles_billplz_prefix_and_encoding() {
    let query = "?billplz%5Bid%5D=bill-1&billplz%5Bpaid%5D=true&billplz%5Bpaid_at%5D=2026-01-01+00%3A00%3A00&other=ignored";
    let values = RedirectPayload::from_query(query);

    assert_eq!(values.get("id").map(String::as_str), Some("bill-1"));
    assert_eq!(values.get("paid").map(String::as_str), Some("true"));
    assert_eq!(
        values.get("paid_at").map(String::as_str),
        Some("2026-01-01 00:00:00")
    );
    assert!(!values.contains_key("other"));
}

#[test]
fn webhook_signature_matches_php_fixture() {
    let mut values = webhook_values();
    values.insert(
        "x_signature".into(),
        "2a76c0d14709c7abaad72643022fb1ec158a6ff7348db418e18970861c796071".into(),
    );

    let payload = client().verify_webhook(&values).expect("valid signature");

    assert_eq!(payload.id.as_deref(), Some("bill-1"));
    assert_eq!(payload.amount.as_deref(), Some("100"));
    assert_eq!(payload.paid, Some(true));
    assert_eq!(payload.signature_valid, Some(true));
}

#[test]
fn parse_webhook_returns_none_for_bad_signature() {
    let mut values = webhook_values();
    values.insert("x_signature".into(), "invalid".into());

    assert!(client().parse_webhook(&values).is_none());
}

#[test]
fn signatures_are_skipped_when_no_key_is_configured() {
    let client = Client::new(Config::new("test-key")).expect("client");
    let values = webhook_values();

    let payload = client.verify_webhook(&values).expect("payload");

    assert_eq!(payload.signature_valid, None);
    assert_eq!(payload.id.as_deref(), Some("bill-1"));
}
