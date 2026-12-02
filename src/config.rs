use std::fmt;
use std::time::Duration;

use crate::error::{Error, Result};

/// The default Mailgun API host (US region), Laravel's `services.mailgun.endpoint` default.
pub const DEFAULT_ENDPOINT: &str = "api.mailgun.net";
/// The EU region API host.
pub const EU_ENDPOINT: &str = "api.eu.mailgun.net";

/// A Mailgun region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Region {
    /// `api.mailgun.net`.
    #[default]
    Us,
    /// `api.eu.mailgun.net`.
    Eu,
}

impl Region {
    /// The API host of the region.
    #[must_use]
    pub fn endpoint(self) -> &'static str {
        match self {
            Self::Us => DEFAULT_ENDPOINT,
            Self::Eu => EU_ENDPOINT,
        }
    }
}

/// Settings of the framework-independent [`MailgunClient`](crate::MailgunClient): the same four
/// values as Laravel's `services.mailgun` array (`domain`, `secret`, `endpoint`, `scheme`).
#[derive(Clone)]
pub struct ClientConfig {
    /// The sending domain, for example `mg.example.com`.
    pub domain: String,
    /// The Mailgun API key. Never logged and redacted from `Debug`.
    pub secret: String,
    /// The API host, optionally with a port: `api.mailgun.net` or `api.eu.mailgun.net`.
    pub endpoint: String,
    /// `https` (default) or `http`, for tests and proxies.
    pub scheme: String,
    /// Whole-request timeout.
    pub timeout: Duration,
}

impl ClientConfig {
    /// Settings for the US region with a 30 second timeout.
    #[must_use]
    pub fn new(domain: impl Into<String>, secret: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
            secret: secret.into(),
            endpoint: DEFAULT_ENDPOINT.to_owned(),
            scheme: "https".to_owned(),
            timeout: Duration::from_secs(30),
        }
    }

    /// Use the API host of a region.
    #[must_use]
    pub fn region(mut self, region: Region) -> Self {
        self.endpoint = region.endpoint().to_owned();
        self
    }

    /// Use another API host, such as `api.eu.mailgun.net` or `127.0.0.1:8080` in tests.
    #[must_use]
    pub fn endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into();
        self
    }

    /// Use `http` or `https`.
    #[must_use]
    pub fn scheme(mut self, scheme: impl Into<String>) -> Self {
        self.scheme = scheme.into();
        self
    }

    /// Set the request timeout.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Check that the settings can be used to send.
    ///
    /// # Errors
    ///
    /// [`Error::Config`] when the domain or the API key is empty, the scheme is not `http` or
    /// `https`, or the endpoint is empty or contains a path.
    pub fn validate(&self) -> Result<()> {
        self.messages_url().map(drop)?;

        if self.secret.trim().is_empty() {
            return Err(Error::Config("the API key is empty; set MAILGUN_SECRET".into()));
        }

        Ok(())
    }

    /// The URL of `POST /v3/{domain}/messages`.
    ///
    /// # Errors
    ///
    /// [`Error::Config`] when the domain, scheme or endpoint are unusable.
    pub fn messages_url(&self) -> Result<String> {
        let domain = self.domain.trim();
        if domain.is_empty() {
            return Err(Error::Config("the domain is empty; set MAILGUN_DOMAIN".into()));
        }
        if domain.contains(|c: char| c.is_whitespace() || matches!(c, '/' | '?' | '#' | '\\')) {
            return Err(Error::Config(format!(
                "the domain `{domain}` is not a valid domain name"
            )));
        }
        let scheme = self.scheme.trim().to_ascii_lowercase();
        if scheme != "http" && scheme != "https" {
            return Err(Error::Config(format!(
                "the scheme must be `http` or `https`, not `{}`",
                self.scheme
            )));
        }
        let endpoint = self.endpoint.trim().trim_end_matches('/');
        if endpoint.is_empty()
            || endpoint.contains("://")
            || endpoint.contains('/')
            || endpoint.contains(char::is_whitespace)
        {
            return Err(Error::Config(format!(
                "the endpoint `{}` must be a host name such as `{DEFAULT_ENDPOINT}`",
                self.endpoint
            )));
        }

        Ok(format!("{scheme}://{endpoint}/v3/{domain}/messages"))
    }
}

impl fmt::Debug for ClientConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientConfig")
            .field("domain", &self.domain)
            .field(
                "secret",
                &if self.secret.is_empty() {
                    "<unset>"
                } else {
                    "<redacted>"
                },
            )
            .field("endpoint", &self.endpoint)
            .field("scheme", &self.scheme)
            .field("timeout", &self.timeout)
            .finish()
    }
}
