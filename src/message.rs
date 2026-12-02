use std::fmt;

use bytes::Bytes;

use crate::error::{Error, Result};
use crate::options::MailgunOptions;

/// An email address with an optional display name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    email: String,
    name: Option<String>,
}

impl Address {
    /// An address without a display name.
    #[must_use]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: None,
        }
    }

    /// An address with a display name.
    #[must_use]
    pub fn named(email: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: Some(name.into()).filter(|name: &String| !name.is_empty()),
        }
    }

    /// The bare email address.
    #[must_use]
    pub fn email(&self) -> &str {
        &self.email
    }

    /// The display name.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}

impl From<&str> for Address {
    fn from(email: &str) -> Self {
        Self::new(email)
    }
}

impl From<String> for Address {
    fn from(email: String) -> Self {
        Self::new(email)
    }
}

impl From<(&str, &str)> for Address {
    fn from((email, name): (&str, &str)) -> Self {
        Self::named(email, name)
    }
}

/// `Name <email>`, quoting the name when it has characters outside plain words.
impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(name) = &self.name else {
            return f.write_str(&self.email);
        };
        let plain = name.chars().all(|c| {
            c.is_alphanumeric()
                || c == ' '
                || matches!(
                    c,
                    '!' | '#'
                        | '$'
                        | '%'
                        | '&'
                        | '\''
                        | '*'
                        | '+'
                        | '-'
                        | '/'
                        | '='
                        | '?'
                        | '^'
                        | '_'
                        | '`'
                        | '{'
                        | '|'
                        | '}'
                        | '~'
                )
        });
        if plain {
            write!(f, "{name} <{}>", self.email)
        } else {
            write!(
                f,
                "\"{}\" <{}>",
                name.replace('\\', "\\\\").replace('"', "\\\""),
                self.email
            )
        }
    }
}

/// A file sent as `attachment`, or as `inline` when it has a content id.
#[derive(Clone, PartialEq, Eq)]
pub struct Attachment {
    filename: String,
    content_type: String,
    data: Bytes,
    inline: bool,
}

impl Attachment {
    /// A regular attachment.
    #[must_use]
    pub fn new(filename: impl Into<String>, content_type: impl Into<String>, data: impl Into<Bytes>) -> Self {
        Self {
            filename: filename.into(),
            content_type: content_type.into(),
            data: data.into(),
            inline: false,
        }
    }

    /// An inline image or file, referenced from the HTML as `<img src="cid:{content_id}">`.
    ///
    /// Mailgun derives the content id from the part's file name, so `content_id` is sent as the
    /// file name of the `inline` part.
    #[must_use]
    pub fn inline(content_id: impl Into<String>, content_type: impl Into<String>, data: impl Into<Bytes>) -> Self {
        Self {
            filename: content_id.into(),
            content_type: content_type.into(),
            data: data.into(),
            inline: true,
        }
    }

    /// The file name sent with the part (the content id for inline parts).
    #[must_use]
    pub fn filename(&self) -> &str {
        &self.filename
    }

    /// The MIME type.
    #[must_use]
    pub fn content_type(&self) -> &str {
        &self.content_type
    }

    /// The file contents.
    #[must_use]
    pub fn data(&self) -> &Bytes {
        &self.data
    }

    /// Whether the part is sent as `inline` rather than `attachment`.
    #[must_use]
    pub fn is_inline(&self) -> bool {
        self.inline
    }

    /// The multipart field name: `inline` or `attachment`.
    #[must_use]
    pub fn field_name(&self) -> &'static str {
        if self.inline { "inline" } else { "attachment" }
    }
}

impl fmt::Debug for Attachment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attachment")
            .field("filename", &self.filename)
            .field("content_type", &self.content_type)
            .field("bytes", &self.data.len())
            .field("inline", &self.inline)
            .finish()
    }
}

/// A message for `POST /v3/{domain}/messages`.
///
/// ```
/// use laravel_mailgun::MailgunMessage;
///
/// let message = MailgunMessage::new()
///     .from(("billing@example.com", "Acme Billing"))
///     .to("jane@example.com")
///     .subject("Your invoice")
///     .html("<p>Attached.</p>");
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailgunMessage {
    from: Option<Address>,
    reply_to: Vec<Address>,
    to: Vec<Address>,
    cc: Vec<Address>,
    bcc: Vec<Address>,
    subject: Option<String>,
    text: Option<String>,
    html: Option<String>,
    amp_html: Option<String>,
    headers: Vec<(String, String)>,
    attachments: Vec<Attachment>,
    options: MailgunOptions,
}

impl MailgunMessage {
    /// An empty message.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the sender.
    #[must_use]
    pub fn from(mut self, from: impl Into<Address>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// Add a `Reply-To` address (sent as the `h:Reply-To` header).
    #[must_use]
    pub fn reply_to(mut self, address: impl Into<Address>) -> Self {
        self.reply_to.push(address.into());
        self
    }

    /// Add a `To` recipient.
    #[must_use]
    pub fn to(mut self, address: impl Into<Address>) -> Self {
        self.to.push(address.into());
        self
    }

    /// Add a `Cc` recipient.
    #[must_use]
    pub fn cc(mut self, address: impl Into<Address>) -> Self {
        self.cc.push(address.into());
        self
    }

    /// Add a `Bcc` recipient.
    #[must_use]
    pub fn bcc(mut self, address: impl Into<Address>) -> Self {
        self.bcc.push(address.into());
        self
    }

    /// Set the subject.
    #[must_use]
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }

    /// Set the plain text body.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Set the HTML body.
    #[must_use]
    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.html = Some(html.into());
        self
    }

    /// Set the AMP body (`amp-html`).
    #[must_use]
    pub fn amp_html(mut self, amp_html: impl Into<String>) -> Self {
        self.amp_html = Some(amp_html.into());
        self
    }

    /// Add a custom header, sent as `h:Name`.
    #[must_use]
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Add an attachment or inline file.
    #[must_use]
    pub fn attach(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    /// Set the Mailgun-only options.
    #[must_use]
    pub fn options(mut self, options: MailgunOptions) -> Self {
        self.options = options;
        self
    }

    /// The files of the message, in order.
    #[must_use]
    pub fn attachments(&self) -> &[Attachment] {
        &self.attachments
    }

    /// The text form fields of the multipart request, in a stable order.
    ///
    /// # Errors
    ///
    /// [`Error::Message`] when the sender or all recipients are missing, or an address, header
    /// name or header value contains a line break.
    pub fn fields(&self) -> Result<Vec<(String, String)>> {
        let from = self
            .from
            .as_ref()
            .ok_or_else(|| Error::Message("the message has no sender".into()))?;
        if self.to.is_empty() && self.cc.is_empty() && self.bcc.is_empty() {
            return Err(Error::Message("the message has no recipient".into()));
        }

        let mut fields = vec![("from".to_owned(), checked(from.to_string(), "the sender")?)];
        for (name, list) in [("to", &self.to), ("cc", &self.cc), ("bcc", &self.bcc)] {
            for address in list {
                fields.push((name.to_owned(), checked(address.to_string(), name)?));
            }
        }
        if let Some(subject) = &self.subject {
            fields.push(("subject".to_owned(), checked(subject.clone(), "the subject")?));
        }
        if let Some(text) = &self.text {
            fields.push(("text".to_owned(), text.clone()));
        }
        if let Some(html) = &self.html {
            fields.push(("html".to_owned(), html.clone()));
        }
        if let Some(amp) = &self.amp_html {
            fields.push(("amp-html".to_owned(), amp.clone()));
        }
        if !self.reply_to.is_empty() {
            let list = self
                .reply_to
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            fields.push(("h:Reply-To".to_owned(), checked(list, "Reply-To")?));
        }
        for (name, value) in &self.headers {
            if name.is_empty() || name.contains(|c: char| c.is_control() || c.is_whitespace() || c == ':') {
                return Err(Error::Message(format!("`{name}` is not a valid header name")));
            }
            fields.push((
                format!("h:{name}"),
                checked(value.clone(), &format!("the `{name}` header"))?,
            ));
        }
        fields.extend(self.options.fields()?);

        Ok(fields)
    }
}

fn checked(value: String, what: &str) -> Result<String> {
    if value.contains(['\r', '\n']) {
        return Err(Error::Message(format!("{what} contains a line break")));
    }

    Ok(value)
}
