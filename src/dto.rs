use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

fn truthy(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(value) => Some(*value),
        Value::Number(number) => number.as_i64().map(|value| value != 0),
        Value::String(value) => match value.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" => Some(true),
            "false" | "0" | "no" | "" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn de_bool_opt<'de, D>(deserializer: D) -> Result<Option<bool>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(value.and_then(|value| truthy(&value)))
}

pub(crate) fn de_i64_opt<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;

    Ok(value.and_then(|value| match value {
        Value::Number(number) => number.as_i64(),
        Value::String(value) => value.trim().parse().ok(),
        _ => None,
    }))
}

pub(crate) fn de_string_opt<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;

    Ok(value.and_then(|value| match value {
        Value::String(value) => Some(value),
        Value::Number(value) => Some(value.to_string()),
        Value::Bool(value) => Some(value.to_string()),
        Value::Null => None,
        other => Some(other.to_string()),
    }))
}

/// A Billplz Bill object.
///
/// Unknown fields returned by Billplz are kept in [`Bill::extra`] so a newer
/// API response never loses data during a round trip.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Bill {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_i64_opt"
    )]
    pub amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_1_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_2_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_at: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_bool_opt"
    )]
    pub paid: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transaction_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_signature: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Bill {
    /// Combine a stored Bill with a fresher update. Non-`None` values from
    /// `incoming` win; unknown fields are merged too.
    pub fn merge(self, incoming: Self) -> Self {
        let mut extra = self.extra;
        extra.extend(incoming.extra);

        Self {
            id: incoming.id.or(self.id),
            url: incoming.url.or(self.url),
            collection_id: incoming.collection_id.or(self.collection_id),
            email: incoming.email.or(self.email),
            mobile: incoming.mobile.or(self.mobile),
            name: incoming.name.or(self.name),
            amount: incoming.amount.or(self.amount),
            description: incoming.description.or(self.description),
            callback_url: incoming.callback_url.or(self.callback_url),
            redirect_url: incoming.redirect_url.or(self.redirect_url),
            reference_1: incoming.reference_1.or(self.reference_1),
            reference_1_label: incoming.reference_1_label.or(self.reference_1_label),
            reference_2: incoming.reference_2.or(self.reference_2),
            reference_2_label: incoming.reference_2_label.or(self.reference_2_label),
            paid_at: incoming.paid_at.or(self.paid_at),
            paid: incoming.paid.or(self.paid),
            state: incoming.state.or(self.state),
            transaction_id: incoming.transaction_id.or(self.transaction_id),
            transaction_status: incoming.transaction_status.or(self.transaction_status),
            x_signature: incoming.x_signature.or(self.x_signature),
            extra,
        }
    }
}

/// Payload Billplz sends to `callback_url`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookPayload {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_string_opt"
    )]
    pub amount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_string_opt"
    )]
    pub paid_amount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_at: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_bool_opt"
    )]
    pub paid: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transaction_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_signature: Option<String>,
    /// `None` when no X Signature key is configured, `Some(true/false)` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_valid: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl WebhookPayload {
    pub(crate) fn from_values(
        values: &HashMap<String, String>,
        signature_valid: Option<bool>,
    ) -> Self {
        let mut extra = Map::new();
        for (key, value) in values {
            if !WEBHOOK_KEYS.contains(&key.as_str()) && key != "x_signature" {
                extra.insert(key.clone(), Value::String(value.clone()));
            }
        }

        Self {
            amount: values.get("amount").cloned(),
            collection_id: values.get("collection_id").cloned(),
            due_at: values.get("due_at").cloned(),
            email: values.get("email").cloned(),
            id: values.get("id").cloned(),
            mobile: values.get("mobile").cloned(),
            name: values.get("name").cloned(),
            paid_amount: values.get("paid_amount").cloned(),
            paid_at: values.get("paid_at").cloned(),
            paid: values
                .get("paid")
                .and_then(|value| truthy(&Value::String(value.clone()))),
            state: values.get("state").cloned(),
            transaction_id: values.get("transaction_id").cloned(),
            transaction_status: values.get("transaction_status").cloned(),
            url: values.get("url").cloned(),
            x_signature: values.get("x_signature").cloned(),
            signature_valid,
            extra,
        }
    }

    pub fn to_bill(&self) -> Bill {
        let mut extra = self.extra.clone();
        let mut bill = Bill {
            id: self.id.clone(),
            url: self.url.clone(),
            collection_id: self.collection_id.clone(),
            email: self.email.clone(),
            mobile: self.mobile.clone(),
            name: self.name.clone(),
            amount: self.amount.as_deref().and_then(|value| value.parse().ok()),
            paid_at: self.paid_at.clone(),
            paid: self.paid,
            state: self.state.clone(),
            transaction_id: self.transaction_id.clone(),
            transaction_status: self.transaction_status.clone(),
            x_signature: self.x_signature.clone(),
            ..Bill::default()
        };
        extra.extend(bill.extra);
        bill.extra = extra;

        bill
    }
}

const WEBHOOK_KEYS: [&str; 14] = [
    "amount",
    "collection_id",
    "due_at",
    "email",
    "id",
    "mobile",
    "name",
    "paid_amount",
    "paid_at",
    "paid",
    "state",
    "transaction_id",
    "transaction_status",
    "url",
];

/// Payload from the `redirect_url` query string (`billplz[...]` values).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RedirectPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_at: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_bool_opt"
    )]
    pub paid: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transaction_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_signature: Option<String>,
    /// `None` when no X Signature key is configured, `Some(true/false)` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_valid: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl RedirectPayload {
    pub(crate) fn from_values(
        values: &HashMap<String, String>,
        signature_valid: Option<bool>,
    ) -> Self {
        let mut extra = Map::new();
        for (key, value) in values {
            if !REDIRECT_KEYS.contains(&key.as_str()) && key != "x_signature" {
                extra.insert(key.clone(), Value::String(value.clone()));
            }
        }

        Self {
            id: values.get("id").cloned(),
            paid_at: values.get("paid_at").cloned(),
            paid: values
                .get("paid")
                .and_then(|value| truthy(&Value::String(value.clone()))),
            transaction_id: values.get("transaction_id").cloned(),
            transaction_status: values.get("transaction_status").cloned(),
            x_signature: values.get("x_signature").cloned(),
            signature_valid,
            extra,
        }
    }

    /// Parse a raw query string that uses `billplz[field]=value` keys.
    pub fn from_query(query: &str) -> HashMap<String, String> {
        let mut values = HashMap::new();

        for pair in query.trim_start_matches('?').split('&') {
            if pair.is_empty() {
                continue;
            }

            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let key = key.replace('+', " ");
            let value = value.replace('+', " ");
            let key = urlencoding::decode(&key)
                .map(|decoded| decoded.into_owned())
                .unwrap_or_else(|_| key.to_owned());
            let value = urlencoding::decode(&value)
                .map(|decoded| decoded.into_owned())
                .unwrap_or_else(|_| value.to_owned());

            if let Some(field) = key
                .strip_prefix("billplz[")
                .and_then(|rest| rest.strip_suffix(']'))
            {
                values.insert(field.to_owned(), value);
            }
        }

        values
    }

    pub fn to_bill(&self) -> Bill {
        let mut bill = Bill {
            id: self.id.clone(),
            paid: self.paid,
            paid_at: self.paid_at.clone(),
            transaction_id: self.transaction_id.clone(),
            transaction_status: self.transaction_status.clone(),
            x_signature: self.x_signature.clone(),
            ..Bill::default()
        };
        bill.extra = self.extra.clone();

        bill
    }
}

const REDIRECT_KEYS: [&str; 5] = [
    "id",
    "paid_at",
    "paid",
    "transaction_id",
    "transaction_status",
];

/// Input for [`crate::Client::create_bill`].
#[derive(Debug, Clone, Default)]
pub struct CreateBill {
    pub email: String,
    pub mobile: Option<String>,
    pub name: String,
    pub amount_cents: i64,
    pub callback_url: String,
    pub description: String,
    pub options: BillOptions,
}

impl CreateBill {
    pub fn new(
        email: impl Into<String>,
        name: impl Into<String>,
        amount_cents: i64,
        callback_url: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            email: email.into(),
            mobile: None,
            name: name.into(),
            amount_cents,
            callback_url: callback_url.into(),
            description: description.into(),
            options: BillOptions::default(),
        }
    }

    pub fn mobile(mut self, mobile: impl Into<String>) -> Self {
        self.mobile = Some(mobile.into());
        self
    }

    pub fn redirect_url(mut self, url: impl Into<String>) -> Self {
        self.options.redirect_url = Some(url.into());
        self
    }

    pub fn due_at(mut self, date: impl Into<String>) -> Self {
        self.options.due_at = Some(date.into());
        self
    }

    pub fn reference(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.reference_1_label = Some(label.into());
        self.options.reference_1 = Some(value.into());
        self
    }

    pub fn reference_2(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.reference_2_label = Some(label.into());
        self.options.reference_2 = Some(value.into());
        self
    }

    /// Pass any other Billplz-supported field through.
    pub fn option(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.extra.insert(key.into(), value.into());
        self
    }
}

/// Optional Bill fields. Well-known fields have typed accessors; anything
/// else goes in [`BillOptions::extra`].
#[derive(Debug, Clone, Default)]
pub struct BillOptions {
    pub redirect_url: Option<String>,
    pub due_at: Option<String>,
    pub deliver: Option<bool>,
    pub reference_1: Option<String>,
    pub reference_1_label: Option<String>,
    pub reference_2: Option<String>,
    pub reference_2_label: Option<String>,
    pub extra: BTreeMap<String, String>,
}

/// A Billplz Collection, covering both the v3 and v4 response shapes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Collection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<Logo>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_bool_opt"
    )]
    pub split_header: Option<bool>,
    /// v3 shape: a single split rule object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_payment: Option<Value>,
    /// v4 shape: up to two split rule recipients.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub split_payments: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Logo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumb_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CollectionPage {
    #[serde(default)]
    pub collections: Vec<Collection>,
    #[serde(default)]
    pub page: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct CreateCollection {
    pub title: String,
    pub split_header: Option<bool>,
    pub split_payments: Vec<SplitPayment>,
    pub extra: BTreeMap<String, String>,
}

impl CreateCollection {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn split_payment(mut self, payment: SplitPayment) -> Self {
        self.split_payments.push(payment);
        self
    }

    pub fn option(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.extra.insert(key.into(), value.into());
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct SplitPayment {
    pub email: String,
    pub fixed_cut: Option<i64>,
    pub variable_cut: Option<i64>,
    pub stack_order: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Transaction {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_channel: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TransactionsPage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bill_id: Option<String>,
    #[serde(default)]
    pub transactions: Vec<Transaction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentMethod {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_bool_opt"
    )]
    pub active: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentMethods {
    #[serde(default)]
    pub payment_methods: Vec<PaymentMethod>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentGateway {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_bool_opt"
    )]
    pub active: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentGateways {
    #[serde(default)]
    pub payment_gateways: Vec<PaymentGateway>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FpxBank {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "de_bool_opt"
    )]
    pub active: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FpxBanks {
    #[serde(default)]
    pub banks: Vec<FpxBank>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WebhookRank {
    #[serde(default)]
    pub rank: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CustomerReceiptDelivery {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_receipt_delivery: Option<String>,
}
