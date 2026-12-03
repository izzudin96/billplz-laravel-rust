use serde_json::Value;

/// Everything that can go wrong while talking to Billplz.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("missing configuration: {0}")]
    MissingConfig(&'static str),

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("could not decode Billplz response: {0}")]
    Decode(#[from] serde_json::Error),

    #[error("Billplz API error ({status}) {kind}: {message}")]
    Api {
        status: u16,
        kind: String,
        message: String,
    },

    #[error("signature verification failed: {0}")]
    Signature(String),
}

impl Error {
    pub(crate) async fn from_response(status: u16, response: reqwest::Response) -> Self {
        let body = response.text().await.unwrap_or_default();

        if let Ok(value) = serde_json::from_str::<Value>(&body) {
            if let Some(error) = value.get("error") {
                let kind = error
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("Unknown")
                    .to_owned();

                let message = match error.get("message") {
                    Some(Value::Array(items)) => items
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", "),
                    Some(Value::String(message)) => message.clone(),
                    _ => body.clone(),
                };

                return Self::Api {
                    status,
                    kind,
                    message,
                };
            }
        }

        Self::Api {
            status,
            kind: "Http".to_owned(),
            message: body,
        }
    }
}
