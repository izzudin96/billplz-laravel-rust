use std::time::Duration;

use billplz_laravel::{
    ApiVersion, Client, Config, CreateBill, CreateCollection, Error, SplitPayment,
};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> Client {
    client_with_version(server, ApiVersion::V3)
}

fn client_with_version(server: &MockServer, version: ApiVersion) -> Client {
    Client::new(
        Config::new("test-key")
            .with_collection_id("collection-123")
            .with_base_url(format!("{}/api", server.uri()))
            .with_version(version)
            .with_retries(0, Duration::ZERO),
    )
    .expect("client")
}

#[tokio::test]
async fn create_bill_posts_required_and_optional_fields() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/v3/bills"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "bill-123",
            "url": "https://billplz.test/bills/bill-123",
            "amount": 25900,
            "paid": false,
            "state": "due"
        })))
        .mount(&server)
        .await;

    let bill = CreateBill::new(
        "user@example.com",
        "User Name",
        25900,
        "https://example.com/webhook",
        "Order REF-001",
    )
    .mobile(" 6012-345 678 ")
    .due_at("2026-06-01")
    .reference("Order", "REF-001")
    .option("collection_id", "should-not-override")
    .option("redirect_url", "https://example.com/callback");

    let result = client(&server).create_bill(&bill).await.expect("bill");

    assert_eq!(result.id.as_deref(), Some("bill-123"));
    assert_eq!(result.amount, Some(25900));
    assert_eq!(result.paid, Some(false));

    let requests = server.received_requests().await.expect("requests");
    let body = String::from_utf8(requests[0].body.clone()).expect("utf8");
    let decode = |value: &str| {
        urlencoding::decode(value)
            .expect("percent encoding")
            .into_owned()
    };
    let fields: std::collections::HashMap<_, _> = body
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (decode(key), decode(value)))
        .collect();

    assert_eq!(fields["collection_id"], "collection-123");
    assert_eq!(fields["mobile"], "6012345678");
    assert_eq!(fields["due_at"], "2026-06-01");
    assert_eq!(fields["amount"], "25900");
    assert_eq!(fields["reference_1"], "REF-001");
    assert_eq!(fields["redirect_url"], "https://example.com/callback");
}

#[tokio::test]
async fn create_bill_rejects_invalid_email() {
    let server = MockServer::start().await;

    let bill = CreateBill::new(
        "not-an-email",
        "User Name",
        100,
        "https://example.com/webhook",
        "Invalid email",
    );

    let error = client(&server).create_bill(&bill).await.unwrap_err();

    assert!(matches!(error, Error::InvalidInput(message) if message.contains("email")));
}

#[tokio::test]
async fn get_bill_url_encodes_the_id() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/v3/bills/bill%2F123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "bill/123",
            "paid": true
        })))
        .mount(&server)
        .await;

    let bill = client(&server).get_bill("bill/123").await.expect("bill");

    assert_eq!(bill.id.as_deref(), Some("bill/123"));
    assert_eq!(bill.paid, Some(true));

    let requests = server.received_requests().await.expect("requests");
    assert!(requests[0]
        .url
        .as_str()
        .ends_with("/api/v3/bills/bill%2F123"));
}

#[tokio::test]
async fn api_errors_keep_status_type_and_message() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/v3/bills/bill-1"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "error": {
                "type": "ValidationError",
                "message": ["Invalid amount"]
            }
        })))
        .mount(&server)
        .await;

    let error = client(&server).get_bill("bill-1").await.unwrap_err();

    match error {
        Error::Api {
            status,
            kind,
            message,
        } => {
            assert_eq!(status, 422);
            assert_eq!(kind, "ValidationError");
            assert_eq!(message, "Invalid amount");
        }
        other => panic!("expected API error, got {other:?}"),
    }
}

#[tokio::test]
async fn create_collection_uses_nested_v4_split_keys() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/v4/collections"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "inbmmepb",
            "title": "My First V4 API Collection",
            "split_header": false,
            "split_payments": []
        })))
        .mount(&server)
        .await;

    let collection =
        CreateCollection::new("My First V4 API Collection").split_payment(SplitPayment {
            email: "first@example.com".into(),
            fixed_cut: Some(100),
            variable_cut: None,
            stack_order: Some(0),
        });

    let result = client_with_version(&server, ApiVersion::V4)
        .create_collection(&collection)
        .await
        .expect("collection");

    assert_eq!(result.id.as_deref(), Some("inbmmepb"));

    let requests = server.received_requests().await.expect("requests");
    let body = String::from_utf8(requests[0].body.clone()).expect("utf8");
    assert!(body.contains("split_payments%5B0%5D%5Bemail%5D=first%40example.com"));
    assert!(body.contains("split_payments%5B0%5D%5Bstack_order%5D=0"));
}
