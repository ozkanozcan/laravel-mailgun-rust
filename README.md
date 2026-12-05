# laravel-mailgun

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

Mailgun mail transport for [Laravel Rust](https://laravel.com/rust), with a standalone Mailgun send API client you can
use without the framework. It is the counterpart of `symfony/mailgun-mailer`, which powers Laravel's `mailgun` mailer in
PHP: same settings, same Mailgun HTTP API.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is pre-1.0 and its API may change. All framework code in this
> crate lives in the `integration` module behind the `laravel` feature, so a framework change only touches that layer.
> The core client and message builder do not depend on the framework.

## Installation

```shell
cargo add laravel-mailgun
```

Use only the client, without Laravel Rust:

```shell
cargo add laravel-mailgun --no-default-features
```

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_mailgun::MailgunServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(MailgunServiceProvider);
})
```

The provider registers the `mailgun` config section, the `mailgun` mail driver, a mailer named `mailgun` and a
`MailgunClient` singleton. It does not change your default mailer. Select it in `.env`:

```dotenv
MAIL_MAILER=mailgun
MAIL_FROM_ADDRESS=hello@mg.example.com
MAILGUN_DOMAIN=mg.example.com
MAILGUN_SECRET=key-xxxxxxxx
```

## Configuration

The variable names are the ones used by Laravel's `config/services.php`:

| Variable | Default | Meaning |
| --- | --- | --- |
| `MAILGUN_DOMAIN` | empty | Sending domain. |
| `MAILGUN_SECRET` | empty | Mailgun API key. Never logged, redacted from `Debug`. |
| `MAILGUN_ENDPOINT` | `api.mailgun.net` | API host. Use `api.eu.mailgun.net` for the EU region. |
| `MAILGUN_SCHEME` | `https` | `https` or `http`. |
| `MAILGUN_TIMEOUT` | `30` | Request timeout in seconds. |

Requests go to `{scheme}://{endpoint}/v3/{domain}/messages` with HTTP basic auth `api:<key>`.

To send some mailers through another domain, region or key, define them with `MailgunMailer`:

```rust
use laravel_mailgun::MailgunMailer;

Application::configure().with_config(|config, _| {
    config.mail.add_mailer("eu", MailgunMailer::new().domain("mg.example.eu").endpoint("api.eu.mailgun.net"));
})
```

```rust
mail::mailer("eu").to("jane@example.com").send(message).await?;
```

## Sending mail

Use the framework's mail API as usual:

```rust
use laravel::mail::{self, Attachment, Message};
use laravel_mailgun::{MailgunOptions, Tracking};

mail::to(("jane@example.com", "Jane Doe"))
    .cc("accounts@example.com")
    .send(
        Message::new()
            .subject("Your invoice")
            .html("<p>Thanks! <img src=\"cid:logo\"></p>")
            .text("Thanks!")
            .header("X-Entity-Ref-ID", "42")
            .tag("category", "invoice")
            .embed("logo", Attachment::from_path("storage/logo.png"))
            .attach(Attachment::from_path("storage/invoice.pdf"))
            .with(MailgunOptions::new().tag("billing").tracking(Tracking::HtmlOnly)),
    )
    .await?;
```

How an email maps to the Mailgun API:

| Email | Mailgun form field |
| --- | --- |
| from, to, cc, bcc | `from`, `to`, `cc`, `bcc` (display names kept) |
| reply-to | `h:Reply-To` |
| subject, text, HTML | `subject`, `text`, `html` |
| headers | `h:Name` |
| `tag(name, value)` | `v:name` (custom variable, visible in events and webhooks) |
| attachments | `attachment` |
| inline images (`embed`) | `inline`, file name = content id |
| `MailgunOptions` | `o:tag`, `v:*`, `template`, `t:*`, `recipient-variables`, `o:tracking*`, `o:dkim`, `o:testmode`, `o:deliverytime`, `o:require-tls`, `o:sending-ip*`, and `field(..)` for any other form field |

The Mailgun message id (`<...@mg.example.com>`) is returned in the `SentMessage`.

### Errors and queued mail

A non-2xx answer becomes a `MailgunRejection` (find it with `laravel::Error::downcast_ref`). It carries the HTTP response
as its error source, so a queued email fails without further attempts on a 4xx other than 408, 409 and 429, and is
retried on 5xx, 408, 409, 429 and connection errors. Errors never contain the API key.

## Without Laravel

```rust
use laravel_mailgun::{ClientConfig, MailgunClient, MailgunMessage, Region};

let client = MailgunClient::new(ClientConfig::new("mg.example.com", "key-xxx").region(Region::Eu))?;
let sent = client
    .send(&MailgunMessage::new().from("hello@mg.example.com").to("jane@example.com").subject("Hi").text("Hello"))
    .await?;
println!("{}", sent.id);
```

## Feature flags

| Feature | Default | Adds |
| --- | --- | --- |
| `laravel` | yes | `laravel-rust` integration: config section, service provider, `mailgun` driver and `MailgunOptions` as a transport option. |

## Testing

```shell
cargo test
cargo test --no-default-features
```

Tests use a local `wiremock` server and never contact Mailgun. In your application, `laravel::mail::fake()` replaces
all transports, including this one.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-mailgun-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE).
