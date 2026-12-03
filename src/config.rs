use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use crate::error::Error;

/// API path version used for Bills and Collections.
///
/// Billplz only documents Bill endpoints under `v3`; `v4` is used for
/// Collections, Webhook Rank, and Payment Gateways. The version is kept
/// configurable, matching the PHP package, but Bills default to `v3`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ApiVersion {
    #[default]
    V3,
    V4,
}

impl ApiVersion {
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::V3 => "v3",
            Self::V4 => "v4",
        }
    }
}

impl fmt::Display for ApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.path())
    }
}

impl FromStr for ApiVersion {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "v3" => Ok(Self::V3),
            "v4" => Ok(Self::V4),
            other => Err(Error::InvalidInput(format!(
                "unsupported Billplz API version `{other}`; expected v3 or v4"
            ))),
        }
    }
}

/// Client configuration.
///
/// Construct with [`Config::new`] and chain the `with_*` helpers. Defaults are
/// explicit and match the PHP package: production endpoint, 10s timeout, one
/// retry with a 200ms delay.
#[derive(Debug, Clone)]
pub struct Config {
    pub api_key: String,
    pub x_signature_key: Option<String>,
    pub collection_id: Option<String>,
    pub sandbox: bool,
    pub version: ApiVersion,
    pub timeout: Duration,
    pub retries: u32,
    pub retry_delay: Duration,
    pub user_agent: String,
    /// Override the API root (for tests or a proxy). Must not end in a slash.
    pub base_url: Option<String>,
}

impl Config {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            x_signature_key: None,
            collection_id: None,
            sandbox: false,
            version: ApiVersion::V3,
            timeout: Duration::from_secs(10),
            retries: 1,
            retry_delay: Duration::from_millis(200),
            user_agent: format!("billplz-laravel-rust/{}", env!("CARGO_PKG_VERSION")),
            base_url: None,
        }
    }

    pub fn with_collection_id(mut self, collection_id: impl Into<String>) -> Self {
        self.collection_id = Some(collection_id.into());
        self
    }

    pub fn with_x_signature_key(mut self, key: impl Into<String>) -> Self {
        self.x_signature_key = Some(key.into());
        self
    }

    pub fn with_sandbox(mut self, sandbox: bool) -> Self {
        self.sandbox = sandbox;
        self
    }

    pub fn with_version(mut self, version: ApiVersion) -> Self {
        self.version = version;
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_retries(mut self, retries: u32, retry_delay: Duration) -> Self {
        self.retries = retries;
        self.retry_delay = retry_delay;
        self
    }

    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into().trim_end_matches('/').to_owned());
        self
    }
}
