//! Typed errors for the Mailgun client.

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong while building or sending a message.
///
/// No variant ever contains the API key.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Mailgun answered with a non-2xx status.
    #[error(transparent)]
    Api(#[from] ApiError),
    /// The client settings are unusable (missing domain or key, invalid endpoint, ...).
    #[error("Invalid Mailgun configuration: {0}")]
    Config(String),
    /// The message cannot be sent as built (no sender, no recipient, a line break in a header, ...).
    #[error("Invalid Mailgun message: {0}")]
    Message(String),
    /// The request never produced a Mailgun answer (connection, timeout, TLS).
    ///
    /// The request URL is stripped from the error.
    #[error("Mailgun request failed: {0}")]
    Http(#[source] reqwest::Error),
    /// Mailgun answered 2xx with a body that is not the documented `{ "id", "message" }` JSON.
    #[error("Mailgun returned an unexpected response: {0}")]
    Response(String),
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error.without_url())
    }
}

impl Error {
    /// The HTTP status when this is an [`ApiError`].
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api(error) => Some(error.status()),
            _ => None,
        }
    }
}

/// An error answered by the Mailgun API.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Mailgun API error [{status}]: {message}")]
pub struct ApiError {
    status: u16,
    message: String,
}

impl ApiError {
    /// Create an API error from an HTTP status and Mailgun's message.
    #[must_use]
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    /// The HTTP status code.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status
    }

    /// Mailgun's `message` (or the plain response body when it was not JSON).
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// HTTP 401: the API key is invalid or missing.
    #[must_use]
    pub fn is_unauthorized(&self) -> bool {
        self.status == 401
    }

    /// HTTP 429: rate limited.
    #[must_use]
    pub fn is_rate_limit(&self) -> bool {
        self.status == 429
    }

    /// A 4xx that sending again cannot fix (everything but 408, 409 and 429).
    #[must_use]
    pub fn is_permanent(&self) -> bool {
        (400..500).contains(&self.status) && !matches!(self.status, 408 | 409 | 429)
    }
}

/// Extract Mailgun's `message` from an error body, falling back to the (shortened) plain text.
pub(crate) fn error_message(body: &[u8]) -> String {
    #[derive(serde::Deserialize)]
    struct Body {
        message: Option<String>,
    }

    if let Ok(Body { message: Some(message) }) = serde_json::from_slice(body) {
        return message;
    }

    let text = String::from_utf8_lossy(body);
    let text = text.trim();
    if text.chars().count() > 300 {
        let mut shortened: String = text.chars().take(300).collect();
        shortened.push_str("...");
        return shortened;
    }

    text.to_owned()
}
