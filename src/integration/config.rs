use std::fmt;

use ::laravel::config::Section;
use ::laravel::config::mail::MailerConfig;
use ::laravel::time::ExactDuration;

use crate::config::ClientConfig;

/// The name of the mail driver, and of the mailer the service provider adds.
pub const DRIVER: &str = "mailgun";

/// The `mailgun` configuration section, read from the environment with the variable names Laravel's
/// `config/services.php` uses for Mailgun.
///
/// Override single fields in `src/app.rs` with
/// `config.section_mut::<MailgunConfig>().endpoint = "api.eu.mailgun.net".into()`.
#[derive(Clone, Section)]
pub struct MailgunConfig {
    /// The sending domain (`services.mailgun.domain`).
    #[env("MAILGUN_DOMAIN")]
    pub domain: String,
    /// The Mailgun API key (`services.mailgun.secret`).
    #[env("MAILGUN_SECRET")]
    pub secret: String,
    /// The API host: `api.mailgun.net` (US) or `api.eu.mailgun.net` (EU).
    #[env("MAILGUN_ENDPOINT", default = "api.mailgun.net")]
    pub endpoint: String,
    /// `https` or `http` (`services.mailgun.scheme`).
    #[env("MAILGUN_SCHEME", default = "https")]
    pub scheme: String,
    /// Request timeout.
    #[env("MAILGUN_TIMEOUT", seconds, default = 30)]
    pub timeout: ExactDuration,
}

impl fmt::Debug for MailgunConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailgunConfig")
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
            .finish_non_exhaustive()
    }
}

impl MailgunConfig {
    /// The framework-independent client settings for this section.
    #[must_use]
    pub fn client_config(&self) -> ClientConfig {
        ClientConfig {
            domain: self.domain.clone(),
            secret: self.secret.clone(),
            endpoint: self.endpoint.clone(),
            scheme: self.scheme.clone(),
            timeout: self.timeout.into(),
        }
    }
}

/// Settings of one mailer that sends through Mailgun, overriding the [`MailgunConfig`] section.
///
/// Use it to send some mailers through another domain or region:
///
/// ```
/// use laravel::config::mail::Mail;
/// use laravel_mailgun::MailgunMailer;
///
/// let mut mail = Mail::default();
/// mail.add_mailer("eu", MailgunMailer::new().domain("mg.example.eu").endpoint("api.eu.mailgun.net"));
/// ```
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MailgunMailer {
    /// Sending domain, or `None` for `MAILGUN_DOMAIN`.
    pub domain: Option<String>,
    /// API key, or `None` for `MAILGUN_SECRET`.
    pub secret: Option<String>,
    /// API host, or `None` for `MAILGUN_ENDPOINT`.
    pub endpoint: Option<String>,
    /// Scheme, or `None` for `MAILGUN_SCHEME`.
    pub scheme: Option<String>,
}

impl MailgunMailer {
    /// A mailer that uses the section's settings.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Send through this domain.
    #[must_use]
    pub fn domain(mut self, domain: impl Into<String>) -> Self {
        self.domain = Some(domain.into());
        self
    }

    /// Use this API key.
    #[must_use]
    pub fn secret(mut self, secret: impl Into<String>) -> Self {
        self.secret = Some(secret.into());
        self
    }

    /// Use this API host.
    #[must_use]
    pub fn endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = Some(endpoint.into());
        self
    }

    /// Use this scheme.
    #[must_use]
    pub fn scheme(mut self, scheme: impl Into<String>) -> Self {
        self.scheme = Some(scheme.into());
        self
    }

    /// The section's settings with this mailer's overrides applied.
    #[must_use]
    pub fn apply(&self, section: &MailgunConfig) -> ClientConfig {
        let mut config = section.client_config();
        if let Some(domain) = &self.domain {
            config.domain.clone_from(domain);
        }
        if let Some(secret) = &self.secret {
            config.secret.clone_from(secret);
        }
        if let Some(endpoint) = &self.endpoint {
            config.endpoint.clone_from(endpoint);
        }
        if let Some(scheme) = &self.scheme {
            config.scheme.clone_from(scheme);
        }

        config
    }
}

impl fmt::Debug for MailgunMailer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailgunMailer")
            .field("domain", &self.domain)
            .field("secret", &self.secret.as_ref().map(|_| "<redacted>"))
            .field("endpoint", &self.endpoint)
            .field("scheme", &self.scheme)
            .finish()
    }
}

impl From<MailgunMailer> for MailerConfig {
    fn from(mailer: MailgunMailer) -> Self {
        MailerConfig::custom(DRIVER).settings(mailer).into()
    }
}
