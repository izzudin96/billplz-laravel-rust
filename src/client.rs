use std::collections::HashMap;

use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::config::{ApiVersion, Config};
use crate::dto::{
    Bill, Collection, CollectionPage, CreateBill, CreateCollection, CustomerReceiptDelivery,
    FpxBanks, PaymentGateways, PaymentMethods, RedirectPayload, TransactionsPage, WebhookPayload,
    WebhookRank,
};
use crate::error::Error;
use crate::signature;

/// Async Billplz client.
///
/// ```no_run
/// # async fn run() -> Result<(), billplz_laravel::Error> {
/// use billplz_laravel::{Client, Config, CreateBill};
///
/// let client = Client::new(
///     Config::new("your-api-key").with_collection_id("your-collection-id"),
/// )?;
///
/// let bill = client
///     .create_bill(&CreateBill::new(
///         "user@example.com",
///         "User Name",
///         25900,
///         "https://example.com/webhook",
///         "Order REF-001",
///     ))
///     .await?;
///
/// println!("{:?}", bill.url);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    config: Config,
}

impl Client {
    /// Build a client. Fails fast when the API key is missing.
    pub fn new(config: Config) -> Result<Self, Error> {
        if config.api_key.trim().is_empty() {
            return Err(Error::MissingConfig("api_key"));
        }

        if let Some(base_url) = &config.base_url {
            if base_url.trim().is_empty() {
                return Err(Error::InvalidInput("base_url must not be empty".into()));
            }
        }

        let http = reqwest::Client::builder()
            .timeout(config.timeout)
            .user_agent(config.user_agent.clone())
            .build()?;

        Ok(Self { http, config })
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn set_collection_id(&mut self, collection_id: impl Into<String>) {
        self.config.collection_id = Some(collection_id.into());
    }

    // -- Bills -------------------------------------------------------------

    /// Create a Bill. Requires `collection_id` in [`Config`].
    pub async fn create_bill(&self, bill: &CreateBill) -> Result<Bill, Error> {
        let collection_id = self
            .config
            .collection_id
            .as_deref()
            .ok_or(Error::MissingConfig("collection_id"))?;

        validate_bill(bill)?;

        let mut form = HashMap::new();

        insert_opt(
            &mut form,
            "redirect_url",
            bill.options.redirect_url.as_deref(),
        );
        insert_opt(&mut form, "due_at", bill.options.due_at.as_deref());
        insert_opt(
            &mut form,
            "deliver",
            bill.options
                .deliver
                .map(|value| if value { "true" } else { "false" }),
        );
        insert_opt(
            &mut form,
            "reference_1",
            bill.options.reference_1.as_deref(),
        );
        insert_opt(
            &mut form,
            "reference_1_label",
            bill.options.reference_1_label.as_deref(),
        );
        insert_opt(
            &mut form,
            "reference_2",
            bill.options.reference_2.as_deref(),
        );
        insert_opt(
            &mut form,
            "reference_2_label",
            bill.options.reference_2_label.as_deref(),
        );

        for (key, value) in &bill.options.extra {
            insert_opt(&mut form, key, Some(value.as_str()));
        }

        // Required fields always win over pass-through options.
        form.insert("collection_id".to_owned(), collection_id.to_owned());
        form.insert("email".to_owned(), bill.email.trim().to_owned());
        form.insert("name".to_owned(), bill.name.trim().to_owned());
        form.insert("amount".to_owned(), bill.amount_cents.to_string());
        form.insert(
            "callback_url".to_owned(),
            bill.callback_url.trim().to_owned(),
        );
        form.insert("description".to_owned(), bill.description.trim().to_owned());

        if let Some(mobile) = bill.mobile.as_deref().and_then(normalize_mobile) {
            form.insert("mobile".to_owned(), mobile);
        }

        let url = format!("{}/bills", self.version_root());
        let value = self.execute(Method::POST, &url, Some(&form)).await?;

        Ok(serde_json::from_value(value)?)
    }

    /// Retrieve a Bill so you can check its current state.
    pub async fn get_bill(&self, bill_id: &str) -> Result<Bill, Error> {
        let bill_id = require_id(bill_id, "bill_id")?;
        let url = format!("{}/bills/{}", self.version_root(), encode(&bill_id));
        let value = self.execute(Method::GET, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    /// Delete a due Bill. Paid Bills cannot be deleted.
    pub async fn delete_bill(&self, bill_id: &str) -> Result<(), Error> {
        let bill_id = require_id(bill_id, "bill_id")?;
        let url = format!("{}/bills/{}", self.version_root(), encode(&bill_id));
        self.execute(Method::DELETE, &url, None).await?;

        Ok(())
    }

    pub async fn get_transactions(
        &self,
        bill_id: &str,
        page: Option<u32>,
        status: Option<TransactionStatus>,
    ) -> Result<TransactionsPage, Error> {
        let bill_id = require_id(bill_id, "bill_id")?;
        let mut url = format!(
            "{}/bills/{}/transactions",
            self.version_root(),
            encode(&bill_id)
        );

        let mut query = Vec::new();
        if let Some(page) = page {
            query.push(format!("page={page}"));
        }
        if let Some(status) = status {
            query.push(format!("status={}", status.as_str()));
        }
        if !query.is_empty() {
            url.push('?');
            url.push_str(&query.join("&"));
        }

        let value = self.execute(Method::GET, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    // -- Collections -------------------------------------------------------

    pub async fn create_collection(
        &self,
        collection: &CreateCollection,
    ) -> Result<Collection, Error> {
        if collection.title.trim().is_empty() {
            return Err(Error::InvalidInput("collection title is required".into()));
        }

        let mut form = HashMap::new();
        form.insert("title".to_owned(), collection.title.trim().to_owned());

        for (key, value) in &collection.extra {
            insert_opt(&mut form, key, Some(value.as_str()));
        }

        if self.config.version == ApiVersion::V3 {
            if let Some(payment) = collection.split_payments.first() {
                form.insert("split_payment[email]".to_owned(), payment.email.clone());
                insert_cut(&mut form, "split_payment[fixed_cut]", payment.fixed_cut);
                insert_cut(
                    &mut form,
                    "split_payment[variable_cut]",
                    payment.variable_cut,
                );
                if let Some(header) = collection.split_header {
                    form.insert("split_payment[split_header]".to_owned(), bool_form(header));
                }
            }
        } else {
            if let Some(header) = collection.split_header {
                form.insert("split_header".to_owned(), bool_form(header));
            }
            for (index, payment) in collection.split_payments.iter().enumerate() {
                let prefix = format!("split_payments[{index}]");
                form.insert(format!("{prefix}[email]"), payment.email.clone());
                insert_cut(
                    &mut form,
                    &format!("{prefix}[fixed_cut]"),
                    payment.fixed_cut,
                );
                insert_cut(
                    &mut form,
                    &format!("{prefix}[variable_cut]"),
                    payment.variable_cut,
                );
                insert_cut(
                    &mut form,
                    &format!("{prefix}[stack_order]"),
                    payment.stack_order,
                );
            }
        }

        let url = format!("{}/collections", self.version_root());
        let value = self.execute(Method::POST, &url, Some(&form)).await?;

        Ok(serde_json::from_value(value)?)
    }

    pub async fn get_collection(&self, collection_id: &str) -> Result<Collection, Error> {
        let collection_id = require_id(collection_id, "collection_id")?;
        let url = format!(
            "{}/collections/{}",
            self.version_root(),
            encode(&collection_id)
        );
        let value = self.execute(Method::GET, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    pub async fn list_collections(
        &self,
        page: Option<u32>,
        status: Option<CollectionStatus>,
    ) -> Result<CollectionPage, Error> {
        let mut url = format!("{}/collections", self.version_root());
        let mut query = Vec::new();

        if let Some(page) = page {
            query.push(format!("page={page}"));
        }
        if let Some(status) = status {
            query.push(format!("status={}", status.as_str()));
        }
        if !query.is_empty() {
            url.push('?');
            url.push_str(&query.join("&"));
        }

        let value = self.execute(Method::GET, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    pub async fn activate_collection(&self, collection_id: &str) -> Result<(), Error> {
        self.collection_action(collection_id, "activate").await
    }

    pub async fn deactivate_collection(&self, collection_id: &str) -> Result<(), Error> {
        self.collection_action(collection_id, "deactivate").await
    }

    async fn collection_action(&self, collection_id: &str, action: &str) -> Result<(), Error> {
        let collection_id = require_id(collection_id, "collection_id")?;
        let url = format!(
            "{}/collections/{}/{}",
            self.version_root(),
            encode(&collection_id),
            action
        );
        self.execute(Method::POST, &url, None).await?;

        Ok(())
    }

    // -- Payment methods and gateways --------------------------------------

    pub async fn get_payment_methods(&self, collection_id: &str) -> Result<PaymentMethods, Error> {
        let collection_id = require_id(collection_id, "collection_id")?;
        let url = format!(
            "{}/collections/{}/payment_methods",
            self.version_root(),
            encode(&collection_id)
        );
        let value = self.execute(Method::GET, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    /// Enable exactly the given payment method codes; omitted codes are disabled.
    pub async fn update_payment_methods(
        &self,
        collection_id: &str,
        codes: &[impl AsRef<str>],
    ) -> Result<PaymentMethods, Error> {
        let collection_id = require_id(collection_id, "collection_id")?;
        let mut form = HashMap::new();

        for (index, code) in codes.iter().enumerate() {
            form.insert(
                format!("payment_methods[{index}][code]"),
                code.as_ref().to_owned(),
            );
        }

        let url = format!(
            "{}/collections/{}/payment_methods",
            self.version_root(),
            encode(&collection_id)
        );
        let value = self.execute(Method::PUT, &url, Some(&form)).await?;

        Ok(serde_json::from_value(value)?)
    }

    pub async fn get_fpx_banks(&self) -> Result<FpxBanks, Error> {
        let url = format!("{}/fpx_banks", self.version_root());
        let value = self.execute(Method::GET, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    pub async fn get_payment_gateways(&self) -> Result<PaymentGateways, Error> {
        let url = format!("{}/v4/payment_gateways", self.api_base());
        let value = self.execute(Method::GET, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    // -- V4 account and collection settings --------------------------------

    pub async fn get_webhook_rank(&self) -> Result<WebhookRank, Error> {
        let url = format!("{}/v4/webhook_rank", self.api_base());
        let value = self.execute(Method::GET, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    pub async fn customer_receipt_delivery(
        &self,
        collection_id: &str,
    ) -> Result<CustomerReceiptDelivery, Error> {
        self.receipt_delivery(collection_id, None, Method::GET)
            .await
    }

    pub async fn activate_customer_receipt_delivery(
        &self,
        collection_id: &str,
    ) -> Result<(), Error> {
        self.receipt_delivery(collection_id, Some("activate"), Method::POST)
            .await
            .map(|_| ())
    }

    pub async fn deactivate_customer_receipt_delivery(
        &self,
        collection_id: &str,
    ) -> Result<(), Error> {
        self.receipt_delivery(collection_id, Some("deactivate"), Method::POST)
            .await
            .map(|_| ())
    }

    pub async fn reset_customer_receipt_delivery(&self, collection_id: &str) -> Result<(), Error> {
        self.receipt_delivery(collection_id, Some("global"), Method::POST)
            .await
            .map(|_| ())
    }

    async fn receipt_delivery(
        &self,
        collection_id: &str,
        action: Option<&str>,
        method: Method,
    ) -> Result<CustomerReceiptDelivery, Error> {
        let collection_id = require_id(collection_id, "collection_id")?;
        let mut url = format!(
            "{}/v4/collections/{}/customer_receipt_delivery",
            self.api_base(),
            encode(&collection_id)
        );
        if let Some(action) = action {
            url.push('/');
            url.push_str(action);
        }

        let value = self.execute(method, &url, None).await?;

        Ok(serde_json::from_value(value)?)
    }

    // -- Callback and webhook verification ---------------------------------

    /// Strict redirect verification. Pass the unprefixed `billplz[...]` values.
    ///
    /// Without a configured X Signature key the signature is skipped and
    /// `signature_valid` is `None`, matching the PHP package.
    pub fn verify_redirect(
        &self,
        values: &HashMap<String, String>,
    ) -> Result<RedirectPayload, Error> {
        let Some(key) = self.config.x_signature_key.as_deref() else {
            return Ok(RedirectPayload::from_values(values, None));
        };

        let given = values
            .get("x_signature")
            .ok_or_else(|| Error::Signature("missing x_signature in redirect".into()))?;

        if !signature::verify(
            &signature::hmac_sha256(key, &signature::redirect_source_string(values)),
            given,
        ) {
            return Err(Error::Signature("redirect signature mismatch".into()));
        }

        Ok(RedirectPayload::from_values(values, Some(true)))
    }

    /// Best-effort redirect parser for UX callbacks.
    ///
    /// Returns `None` only when `id` is missing. A configured but invalid
    /// signature yields `signature_valid = Some(false)`.
    pub fn parse_redirect(&self, values: &HashMap<String, String>) -> Option<RedirectPayload> {
        if !values.contains_key("id") {
            return None;
        }

        let signature_valid = match self.config.x_signature_key.as_deref() {
            None => None,
            Some(key) => match values.get("x_signature") {
                None => Some(false),
                Some(given) => Some(signature::verify(
                    &signature::hmac_sha256(key, &signature::redirect_source_string(values)),
                    given,
                )),
            },
        };

        Some(RedirectPayload::from_values(values, signature_valid))
    }

    /// Strict webhook verification. Pass the raw POST fields.
    pub fn verify_webhook(
        &self,
        values: &HashMap<String, String>,
    ) -> Result<WebhookPayload, Error> {
        let Some(key) = self.config.x_signature_key.as_deref() else {
            return Ok(WebhookPayload::from_values(values, None));
        };

        let given = values
            .get("x_signature")
            .ok_or_else(|| Error::Signature("missing x_signature in webhook".into()))?;

        if !signature::verify(
            &signature::hmac_sha256(key, &signature::webhook_source_string(values)),
            given,
        ) {
            return Err(Error::Signature("webhook signature mismatch".into()));
        }

        Ok(WebhookPayload::from_values(values, Some(true)))
    }

    /// Best-effort webhook parser. Returns `None` for a missing id or, when a
    /// key is configured, a missing or invalid signature.
    pub fn parse_webhook(&self, values: &HashMap<String, String>) -> Option<WebhookPayload> {
        if !values.contains_key("id") {
            return None;
        }

        let signature_valid = match self.config.x_signature_key.as_deref() {
            None => None,
            Some(key) => {
                let given = values.get("x_signature")?;
                if !signature::verify(
                    &signature::hmac_sha256(key, &signature::webhook_source_string(values)),
                    given,
                ) {
                    return None;
                }
                Some(true)
            }
        };

        Some(WebhookPayload::from_values(values, signature_valid))
    }

    // -- Transport ---------------------------------------------------------

    fn api_base(&self) -> String {
        self.config.base_url.clone().unwrap_or_else(|| {
            let host = if self.config.sandbox {
                "https://www.billplz-sandbox.com"
            } else {
                "https://www.billplz.com"
            };
            format!("{host}/api")
        })
    }

    fn version_root(&self) -> String {
        format!("{}/{}", self.api_base(), self.config.version.path())
    }

    async fn execute(
        &self,
        method: Method,
        url: &str,
        form: Option<&HashMap<String, String>>,
    ) -> Result<Value, Error> {
        let mut attempt = 0;

        loop {
            let mut request = self
                .http
                .request(method.clone(), url)
                .basic_auth(&self.config.api_key, Some(""));

            if let Some(form) = form {
                request = request.form(form);
            }

            match request.send().await {
                Ok(response) => {
                    let status = response.status();

                    if status.is_success() {
                        let body = response.text().await?;
                        if body.trim().is_empty() {
                            return Ok(Value::Object(Map::new()));
                        }
                        return Ok(serde_json::from_str(&body)?);
                    }

                    if retryable_status(status.as_u16()) && attempt < self.config.retries {
                        attempt += 1;
                        tokio::time::sleep(self.config.retry_delay).await;
                        continue;
                    }

                    return Err(Error::from_response(status.as_u16(), response).await);
                }
                Err(error) => {
                    let retryable = error.is_timeout() || error.is_connect() || error.is_request();

                    if retryable && attempt < self.config.retries {
                        attempt += 1;
                        tokio::time::sleep(self.config.retry_delay).await;
                        continue;
                    }

                    return Err(error.into());
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionStatus {
    Pending,
    Completed,
    Failed,
}

impl TransactionStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Completed => "completed",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionStatus {
    Active,
    Inactive,
}

impl CollectionStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
        }
    }
}

fn validate_bill(bill: &CreateBill) -> Result<(), Error> {
    if !valid_email(&bill.email) {
        return Err(Error::InvalidInput(
            "a valid email is required to create a Billplz bill".into(),
        ));
    }
    if bill.name.trim().is_empty() {
        return Err(Error::InvalidInput(
            "name is required to create a Billplz bill".into(),
        ));
    }
    if bill.description.trim().is_empty() {
        return Err(Error::InvalidInput(
            "description is required to create a Billplz bill".into(),
        ));
    }
    if bill.callback_url.trim().is_empty() {
        return Err(Error::InvalidInput(
            "callback_url is required to create a Billplz bill".into(),
        ));
    }
    if bill.amount_cents <= 0 {
        return Err(Error::InvalidInput(
            "amount_cents must be greater than zero".into(),
        ));
    }

    Ok(())
}

fn valid_email(email: &str) -> bool {
    let email = email.trim();
    if email.is_empty() || email.contains(char::is_whitespace) {
        return false;
    }

    match email.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty()
                && !domain.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !domain.contains('@')
        }
        None => false,
    }
}

fn normalize_mobile(mobile: &str) -> Option<String> {
    let normalized: String = mobile
        .chars()
        .filter(|character| character.is_ascii_digit() || *character == '+')
        .collect();

    if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    }
}

fn require_id(id: &str, field: &'static str) -> Result<String, Error> {
    let id = id.trim();
    if id.is_empty() {
        return Err(Error::InvalidInput(format!("{field} is required")));
    }

    Ok(id.to_owned())
}

fn encode(value: &str) -> String {
    urlencoding::encode(value).into_owned()
}

fn insert_opt(form: &mut HashMap<String, String>, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        if !value.is_empty() {
            form.insert(key.to_owned(), value.to_owned());
        }
    }
}

fn insert_cut(form: &mut HashMap<String, String>, key: &str, value: Option<i64>) {
    if let Some(value) = value {
        form.insert(key.to_owned(), value.to_string());
    }
}

fn bool_form(value: bool) -> String {
    if value { "true" } else { "false" }.to_owned()
}

fn retryable_status(status: u16) -> bool {
    status == 429 || (500..=599).contains(&status)
}

#[allow(dead_code)]
fn _assert_deserialize<T: DeserializeOwned>() {}
