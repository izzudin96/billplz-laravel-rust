//! Optional Laravel Rust integration.
//!
//! Enable the `laravel` feature and register [`BillplzServiceProvider`] in
//! `src/app.rs`:
//!
//! ```ignore
//! Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(billplz_laravel::laravel::BillplzServiceProvider);
//!     })
//! ```
//!
//! Then inject the client:
//!
//! ```ignore
//! use billplz_laravel::Client;
//! use laravel::container::Inject;
//!
//! async fn pay(client: Inject<Client>) { /* ... */ }
//! ```

use std::time::Duration;

use laravel::config::{Config as LaravelConfig, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::{ApiVersion, Client, Config};

/// Configuration read from the environment, under the same names as the PHP
/// package.
#[derive(Debug, Clone)]
pub struct BillplzConfig {
    pub api_key: String,
    pub x_signature_key: Option<String>,
    pub collection_id: Option<String>,
    pub sandbox: bool,
    pub version: ApiVersion,
    pub timeout_seconds: u64,
    pub retry_times: u32,
    pub retry_sleep_ms: u64,
    pub user_agent: Option<String>,
}

impl Default for BillplzConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            x_signature_key: None,
            collection_id: None,
            sandbox: false,
            version: ApiVersion::V3,
            timeout_seconds: 10,
            retry_times: 1,
            retry_sleep_ms: 200,
            user_agent: None,
        }
    }
}

impl BillplzConfig {
    pub fn from_env(env: &Env) -> Self {
        Self {
            api_key: env.get("BILLPLZ_API_KEY").unwrap_or_default(),
            x_signature_key: env.get("BILLPLZ_X_SIGNATURE"),
            collection_id: env.get("BILLPLZ_COLLECTION_ID"),
            sandbox: env.get("BILLPLZ_SANDBOX").unwrap_or(false),
            version: env.get("BILLPLZ_VERSION").unwrap_or_default(),
            timeout_seconds: env.get("BILLPLZ_TIMEOUT_SECONDS").unwrap_or(10),
            retry_times: env.get("BILLPLZ_RETRY_TIMES").unwrap_or(1),
            retry_sleep_ms: env.get("BILLPLZ_RETRY_SLEEP_MS").unwrap_or(200),
            user_agent: env.get("BILLPLZ_USER_AGENT"),
        }
    }

    pub fn to_client_config(&self) -> Config {
        let config = Config::new(self.api_key.clone())
            .with_sandbox(self.sandbox)
            .with_version(self.version)
            .with_timeout(Duration::from_secs(self.timeout_seconds))
            .with_retries(self.retry_times, Duration::from_millis(self.retry_sleep_ms));

        let config = match &self.x_signature_key {
            Some(key) => config.with_x_signature_key(key.clone()),
            None => config,
        };

        let config = match &self.collection_id {
            Some(collection_id) => config.with_collection_id(collection_id.clone()),
            None => config,
        };

        match &self.user_agent {
            Some(user_agent) => config.with_user_agent(user_agent.clone()),
            None => config,
        }
    }
}

/// Registers the Billplz client as an application singleton and fails at boot
/// when `BILLPLZ_API_KEY` is missing.
pub struct BillplzServiceProvider;

impl ServiceProvider for BillplzServiceProvider {
    fn config(&self, config: &mut LaravelConfig, env: &Env) {
        config.set(BillplzConfig::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app| async move {
            let config = app.config().section::<BillplzConfig>().to_client_config();

            Ok(Client::new(config)?)
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        if app
            .config()
            .section::<BillplzConfig>()
            .api_key
            .trim()
            .is_empty()
        {
            return Err(laravel::abort_with(
                500,
                "BILLPLZ_API_KEY is not configured",
            ));
        }

        app.resolve::<Client>().await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::config::Env;

    #[test]
    fn reads_the_php_package_environment_names() {
        let env = Env::from_iter([
            ("BILLPLZ_API_KEY", "key"),
            ("BILLPLZ_X_SIGNATURE", "signature"),
            ("BILLPLZ_COLLECTION_ID", "collection"),
            ("BILLPLZ_SANDBOX", "true"),
            ("BILLPLZ_VERSION", "v4"),
            ("BILLPLZ_TIMEOUT_SECONDS", "5"),
            ("BILLPLZ_RETRY_TIMES", "2"),
            ("BILLPLZ_RETRY_SLEEP_MS", "50"),
            ("BILLPLZ_USER_AGENT", "agent"),
        ]);

        let config = BillplzConfig::from_env(&env);

        assert_eq!(config.api_key, "key");
        assert_eq!(config.x_signature_key.as_deref(), Some("signature"));
        assert_eq!(config.collection_id.as_deref(), Some("collection"));
        assert!(config.sandbox);
        assert_eq!(config.version, ApiVersion::V4);
        assert_eq!(config.timeout_seconds, 5);
        assert_eq!(config.retry_times, 2);
        assert_eq!(config.retry_sleep_ms, 50);
        assert_eq!(config.user_agent.as_deref(), Some("agent"));
    }

    #[test]
    fn defaults_match_the_php_package() {
        let config = BillplzConfig::from_env(&Env::from_iter(Vec::<(&str, &str)>::new()));

        assert_eq!(config.version, ApiVersion::V3);
        assert!(!config.sandbox);
        assert_eq!(config.timeout_seconds, 10);
        assert_eq!(config.retry_times, 1);
        assert_eq!(config.retry_sleep_ms, 200);
    }
}
