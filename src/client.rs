use std::fmt;
use std::sync::Once;

use reqwest::multipart::{Form, Part};
use serde::Deserialize;

use crate::config::ClientConfig;
use crate::error::{ApiError, Error, Result, error_message};
use crate::message::MailgunMessage;

/// Mailgun's answer to an accepted message.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Sent {
    /// The message id, for example `<20260101120000.1.abc@mg.example.com>`.
    pub id: String,
    /// Mailgun's text, usually `Queued. Thank you.`.
    pub message: String,
}

/// A small client for Mailgun's `POST /v3/{domain}/messages`, usable without Laravel.
///
/// ```no_run
/// use laravel_mailgun::{ClientConfig, MailgunClient, MailgunMessage, Region};
///
/// # async fn example() -> laravel_mailgun::Result<()> {
/// let client = MailgunClient::new(ClientConfig::new("mg.example.com", "key-...").region(Region::Eu))?;
/// let sent = client
///     .send(&MailgunMessage::new().from("hello@mg.example.com").to("jane@example.com").subject("Hi").text("Hello"))
///     .await?;
/// println!("{}", sent.id);
/// # Ok(()) }
/// ```
///
/// The API key is sent as HTTP basic auth (`api:<key>`) and never appears in errors or `Debug`.
#[derive(Clone)]
pub struct MailgunClient {
    config: ClientConfig,
    url: String,
    http: reqwest::Client,
}

impl fmt::Debug for MailgunClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailgunClient")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl MailgunClient {
    /// Build a client without contacting Mailgun.
    ///
    /// # Errors
    ///
    /// [`Error::Config`] when the settings are unusable, see [`ClientConfig::validate`].
    pub fn new(config: ClientConfig) -> Result<Self> {
        config.validate()?;
        let url = config.messages_url()?;
        install_tls_provider();

        let http = reqwest::Client::builder()
            .timeout(config.timeout)
            // The API key must only ever reach the configured host.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| Error::Config(error.without_url().to_string()))?;

        Ok(Self { config, url, http })
    }

    /// The settings this client was built with.
    #[must_use]
    pub fn config(&self) -> &ClientConfig {
        &self.config
    }

    /// Send a message.
    ///
    /// # Errors
    ///
    /// - [`Error::Message`] when the message is incomplete;
    /// - [`Error::Api`] when Mailgun answers with a non-2xx status;
    /// - [`Error::Http`] when no answer arrives;
    /// - [`Error::Response`] when a 2xx answer is not the documented JSON.
    pub async fn send(&self, message: &MailgunMessage) -> Result<Sent> {
        let mut form = Form::new();
        for (name, value) in message.fields()? {
            form = form.text(name, value);
        }
        for attachment in message.attachments() {
            let part = Part::bytes(attachment.data().to_vec())
                .file_name(attachment.filename().to_owned())
                .mime_str(attachment.content_type())
                .map_err(|error| {
                    Error::Message(format!("invalid content type for `{}`: {error}", attachment.filename()))
                })?;
            form = form.part(attachment.field_name(), part);
        }

        let response = self
            .http
            .post(&self.url)
            .basic_auth("api", Some(&self.config.secret))
            .multipart(form)
            .send()
            .await?;
        let status = response.status();
        let body = response.bytes().await?;
        if !status.is_success() {
            return Err(ApiError::new(status.as_u16(), error_message(&body)).into());
        }

        parse_sent(&body)
    }
}

/// Parse Mailgun's success body.
pub(crate) fn parse_sent(body: &[u8]) -> Result<Sent> {
    serde_json::from_slice(body).map_err(|error| Error::Response(error.to_string()))
}

fn install_tls_provider() {
    static INSTALL: Once = Once::new();

    // reqwest is built without a crypto provider and panics building any client without one...
    INSTALL.call_once(|| {
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            // rustls deprecates the ring provider (no post-quantum key exchange), but the
            // alternative compiles aws-lc's C sources, which laravel-rust avoids too.
            #[allow(deprecated)]
            let _ = rustls::crypto::ring::default_provider().install_default();
        }
    });
}
