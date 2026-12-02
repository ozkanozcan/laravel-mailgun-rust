use ::laravel::http::client;

/// Mailgun answered an email with an error status.
///
/// The transport returns it inside a [`laravel::Error`]; find it with `downcast_ref`. The HTTP
/// response is its [`source`](std::error::Error::source), as a [`client::Error`], so a queued
/// email fails without another attempt when the status is a 4xx other than 408, 409 or 429, and
/// retries otherwise.
///
/// The message quotes Mailgun's `message` and never contains the API key.
#[derive(Debug, thiserror::Error)]
#[error("Mailgun rejected the email with HTTP {status}: {message}")]
pub struct MailgunRejection {
    status: u16,
    message: String,
    #[source]
    response: client::Error,
}

impl MailgunRejection {
    pub(crate) fn new(response: client::Response, message: String) -> Self {
        Self {
            status: response.status().as_u16(),
            message,
            response: client::Error::Status(Box::new(response)),
        }
    }

    /// The HTTP status Mailgun answered with.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status
    }

    /// Mailgun's error message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}
