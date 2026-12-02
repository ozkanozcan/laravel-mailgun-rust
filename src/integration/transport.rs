use std::fmt;
use std::sync::LazyLock;

use ::laravel::http::client::{self, Client, reqwest};
use ::laravel::mail::{Email, SentMessage, Transport, TransportOption};

use crate::client::parse_sent;
use crate::config::ClientConfig;
use crate::error::{Error, Result, error_message};
use crate::integration::error::MailgunRejection;
use crate::message::{Address, Attachment, MailgunMessage};
use crate::options::MailgunOptions;

impl TransportOption for MailgunOptions {
    const NAME: &'static str = "mailgun.options";
}

/// Follows no redirects, so the API key only reaches Mailgun, and never retries, so a queued
/// delivery's tries are the only ones.
static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::new().configure_transport(|transport| {
        transport
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
    })
});

/// Sends Laravel email with Mailgun's `POST /v3/{domain}/messages`.
///
/// The service provider registers it as the `mailgun` mail driver, so applications rarely create
/// one themselves. Requests go through Laravel's HTTP client, so its hooks and tracing see them.
///
/// | Email field | Mailgun field |
/// | --- | --- |
/// | from, to, cc, bcc | `from`, `to`, `cc`, `bcc` |
/// | reply-to | `h:Reply-To` |
/// | subject, text, HTML | `subject`, `text`, `html` |
/// | headers | `h:Name` |
/// | tags (`name`, `value`) | `v:name` = value |
/// | attachments | `attachment` (or `inline`, named after the content id) |
/// | [`MailgunOptions`] | `o:*`, `v:*`, `t:*`, `template`, `recipient-variables` |
///
/// The response `id` is returned as the message id. A 4xx answer other than 408, 409 and 429 is
/// returned as a rejection with the HTTP response as its source, so a queued email fails without
/// further attempts.
pub struct MailgunTransport {
    config: ClientConfig,
    url: String,
}

impl MailgunTransport {
    /// A transport for the given settings, without contacting Mailgun.
    ///
    /// # Errors
    ///
    /// [`Error::Config`] when the domain or key is empty or the endpoint is invalid.
    pub fn new(config: ClientConfig) -> Result<Self> {
        config.validate()?;
        let url = config.messages_url()?;

        Ok(Self { config, url })
    }
}

impl fmt::Debug for MailgunTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailgunTransport")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl Transport for MailgunTransport {
    async fn send(&self, email: &Email) -> ::laravel::Result<SentMessage> {
        let message = build(email).await?;
        let fields = message.fields().map_err(failure)?;

        let mut request = CLIENT
            .post(&self.url)
            .basic_auth("api", &self.config.secret)
            .timeout(self.config.timeout)
            .form(fields);
        for attachment in message.attachments() {
            request = request.attach(
                attachment.field_name(),
                client::Attachment::from_data(attachment.data().clone(), attachment.filename())
                    .mime(attachment.content_type()),
            );
        }

        let response = request.send().await.map_err(::laravel::Error::from)?;
        if !response.successful() {
            let message = error_message(response.bytes());

            return Err(::laravel::Error::new(500, MailgunRejection::new(response, message)));
        }

        let sent = parse_sent(response.bytes()).map_err(failure)?;

        Ok(SentMessage::new(sent.id))
    }
}

fn failure(error: Error) -> ::laravel::Error {
    ::laravel::Error::new(500, error)
}

/// Map the framework's rendered email to a Mailgun message.
async fn build(email: &Email) -> ::laravel::Result<MailgunMessage> {
    let address = |address: &::laravel::mail::Address| match address.name() {
        Some(name) => Address::named(address.email(), name),
        None => Address::new(address.email()),
    };

    let mut message = MailgunMessage::new()
        .from(address(email.from()))
        .subject(email.subject());
    for to in email.to() {
        message = message.to(address(to));
    }
    for cc in email.cc() {
        message = message.cc(address(cc));
    }
    for bcc in email.bcc() {
        message = message.bcc(address(bcc));
    }
    for reply_to in email.reply_to() {
        message = message.reply_to(address(reply_to));
    }
    if let Some(text) = email.text() {
        message = message.text(text);
    }
    if let Some(html) = email.html() {
        message = message.html(html);
    }
    for (name, value) in email.headers() {
        message = message.header(name, value);
    }

    let mut options = email.option::<MailgunOptions>()?.unwrap_or_default();
    for (name, value) in email.tags() {
        options = options.variable(name, value);
    }
    message = message.options(options);

    for attachment in email.attachments() {
        let bytes = attachment.bytes().await?;
        message = message.attach(match attachment.content_id() {
            Some(content_id) => Attachment::inline(content_id, attachment.mime_type(), bytes),
            None => Attachment::new(attachment.file_name(), attachment.mime_type(), bytes),
        });
    }

    Ok(message)
}
