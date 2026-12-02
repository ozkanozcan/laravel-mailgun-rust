use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{Error, Result};

/// Click tracking mode (`o:tracking`, `o:tracking-clicks`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tracking {
    /// Track.
    Yes,
    /// Do not track.
    No,
    /// Track links in the HTML part only.
    HtmlOnly,
}

impl Tracking {
    fn as_str(self) -> &'static str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
            Self::HtmlOnly => "htmlonly",
        }
    }
}

/// Mailgun-only send options: tags, tracking, templates, scheduling and custom variables.
///
/// Every field maps to the `o:`, `v:`, `t:` or plain form field of `POST /v3/{domain}/messages`
/// with the same name. With the `laravel` feature this type is a mail `TransportOption`:
///
/// ```ignore
/// Message::new()
///     .subject("Welcome")
///     .html("<p>Hi</p>")
///     .with(MailgunOptions::new().tag("onboarding").tracking_opens(false));
/// ```
///
/// Other transports ignore it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MailgunOptions {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    variables: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    template: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    template_version: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    template_text: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    template_variables: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    recipient_variables: BTreeMap<String, BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tracking: Option<Tracking>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tracking_clicks: Option<Tracking>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tracking_opens: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dkim: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    require_tls: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    skip_verification: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    testmode: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    deliverytime: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    deliver_within: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sending_ip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sending_ip_pool: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    extra: BTreeMap<String, String>,
}

impl MailgunOptions {
    /// No options.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an `o:tag` (Mailgun accepts several).
    #[must_use]
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    /// Add a custom variable, sent as `v:name`.
    #[must_use]
    pub fn variable(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.variables.insert(name.into(), value.into());
        self
    }

    /// Render a stored Mailgun template (`template`).
    #[must_use]
    pub fn template(mut self, name: impl Into<String>) -> Self {
        self.template = Some(name.into());
        self
    }

    /// Render a specific version of the template (`t:version`).
    #[must_use]
    pub fn template_version(mut self, version: impl Into<String>) -> Self {
        self.template_version = Some(version.into());
        self
    }

    /// Generate a `text/plain` part from the template (`t:text=yes`).
    #[must_use]
    pub fn template_text(mut self) -> Self {
        self.template_text = true;
        self
    }

    /// Add a template variable; all of them are sent JSON-encoded as `t:variables`.
    #[must_use]
    pub fn template_variable(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.template_variables.insert(name.into(), value.into());
        self
    }

    /// Add a per-recipient variable for batch sending; all of them are sent JSON-encoded as
    /// `recipient-variables`.
    #[must_use]
    pub fn recipient_variable(
        mut self,
        recipient: impl Into<String>,
        name: impl Into<String>,
        value: impl Into<Value>,
    ) -> Self {
        self.recipient_variables
            .entry(recipient.into())
            .or_default()
            .insert(name.into(), value.into());
        self
    }

    /// Click and open tracking (`o:tracking`).
    #[must_use]
    pub fn tracking(mut self, tracking: Tracking) -> Self {
        self.tracking = Some(tracking);
        self
    }

    /// Click tracking only (`o:tracking-clicks`).
    #[must_use]
    pub fn tracking_clicks(mut self, tracking: Tracking) -> Self {
        self.tracking_clicks = Some(tracking);
        self
    }

    /// Open tracking only (`o:tracking-opens`).
    #[must_use]
    pub fn tracking_opens(mut self, enabled: bool) -> Self {
        self.tracking_opens = Some(enabled);
        self
    }

    /// Override DKIM signing for this message (`o:dkim`).
    #[must_use]
    pub fn dkim(mut self, enabled: bool) -> Self {
        self.dkim = Some(enabled);
        self
    }

    /// Refuse to deliver without TLS (`o:require-tls`).
    #[must_use]
    pub fn require_tls(mut self, enabled: bool) -> Self {
        self.require_tls = Some(enabled);
        self
    }

    /// Skip TLS certificate and hostname verification (`o:skip-verification`).
    #[must_use]
    pub fn skip_verification(mut self, enabled: bool) -> Self {
        self.skip_verification = Some(enabled);
        self
    }

    /// Accept the message without delivering it (`o:testmode`).
    #[must_use]
    pub fn testmode(mut self, enabled: bool) -> Self {
        self.testmode = Some(enabled);
        self
    }

    /// Schedule delivery at an RFC 2822 date (`o:deliverytime`).
    #[must_use]
    pub fn deliverytime(mut self, rfc2822: impl Into<String>) -> Self {
        self.deliverytime = Some(rfc2822.into());
        self
    }

    /// Deliver within a window such as `1h30m` (`o:deliver-within`).
    #[must_use]
    pub fn deliver_within(mut self, window: impl Into<String>) -> Self {
        self.deliver_within = Some(window.into());
        self
    }

    /// Send from one of the account's IP addresses (`o:sending-ip`).
    #[must_use]
    pub fn sending_ip(mut self, ip: impl Into<String>) -> Self {
        self.sending_ip = Some(ip.into());
        self
    }

    /// Send from an IP pool (`o:sending-ip-pool`).
    #[must_use]
    pub fn sending_ip_pool(mut self, pool: impl Into<String>) -> Self {
        self.sending_ip_pool = Some(pool.into());
        self
    }

    /// Send any other form field as it is, for example `o:archive-to`.
    #[must_use]
    pub fn field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.extra.insert(name.into(), value.into());
        self
    }

    /// The form fields these options add to a message.
    pub(crate) fn fields(&self) -> Result<Vec<(String, String)>> {
        let yes_no = |value: bool| if value { "yes" } else { "no" }.to_owned();
        let mut fields = Vec::new();
        let mut push = |name: &str, value: String| fields.push((name.to_owned(), value));

        for tag in &self.tags {
            push("o:tag", tag.clone());
        }
        for (name, value) in &self.variables {
            push(&format!("v:{name}"), value.clone());
        }
        if let Some(template) = &self.template {
            push("template", template.clone());
        }
        if let Some(version) = &self.template_version {
            push("t:version", version.clone());
        }
        if self.template_text {
            push("t:text", "yes".to_owned());
        }
        if !self.template_variables.is_empty() {
            push("t:variables", json(&self.template_variables)?);
        }
        if !self.recipient_variables.is_empty() {
            push("recipient-variables", json(&self.recipient_variables)?);
        }
        if let Some(tracking) = self.tracking {
            push("o:tracking", tracking.as_str().to_owned());
        }
        if let Some(tracking) = self.tracking_clicks {
            push("o:tracking-clicks", tracking.as_str().to_owned());
        }
        if let Some(enabled) = self.tracking_opens {
            push("o:tracking-opens", yes_no(enabled));
        }
        if let Some(enabled) = self.dkim {
            push("o:dkim", yes_no(enabled));
        }
        if let Some(enabled) = self.require_tls {
            push("o:require-tls", yes_no(enabled));
        }
        if let Some(enabled) = self.skip_verification {
            push("o:skip-verification", yes_no(enabled));
        }
        if let Some(enabled) = self.testmode {
            push("o:testmode", yes_no(enabled));
        }
        if let Some(value) = &self.deliverytime {
            push("o:deliverytime", value.clone());
        }
        if let Some(value) = &self.deliver_within {
            push("o:deliver-within", value.clone());
        }
        if let Some(value) = &self.sending_ip {
            push("o:sending-ip", value.clone());
        }
        if let Some(value) = &self.sending_ip_pool {
            push("o:sending-ip-pool", value.clone());
        }
        for (name, value) in &self.extra {
            push(name, value.clone());
        }

        Ok(fields)
    }
}

fn json(value: &impl Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|error| Error::Message(format!("cannot encode a JSON option: {error}")))
}
