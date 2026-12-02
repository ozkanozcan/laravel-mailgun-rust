//! Sends an email through the `mailgun` mailer.
//!
//! ```shell
//! MAIL_MAILER=mailgun MAIL_FROM_ADDRESS=hello@mg.example.com \
//!   MAILGUN_DOMAIN=mg.example.com MAILGUN_SECRET=key-xxx cargo run --example send
//! ```
//!
//! In a real application the provider is registered in `src/app.rs` and mail is sent from handlers or
//! jobs; this example boots a minimal application and sends one message directly.

use laravel::Application;
use laravel::mail::{self, Message};
use laravel_mailgun::{MailgunOptions, MailgunServiceProvider, Tracking};

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(MailgunServiceProvider);
        })
        .create();

    app.scope(async || {
        let sent = mail::to("jane@example.com")
            .send(
                Message::new()
                    .subject("Welcome to Acme")
                    .html("<p>Thanks for signing up.</p>")
                    .with(MailgunOptions::new().tag("welcome").tracking(Tracking::HtmlOnly)),
            )
            .await?;
        println!("sent: {:?}", sent.id());

        Ok(())
    })
    .await
}
