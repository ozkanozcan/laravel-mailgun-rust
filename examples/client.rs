//! Sends one message with the framework-independent client.
//!
//! ```shell
//! MAILGUN_DOMAIN=mg.example.com MAILGUN_SECRET=key-xxx cargo run --example client --no-default-features
//! ```

use laravel_mailgun::{ClientConfig, MailgunClient, MailgunMessage, MailgunOptions, Region};

#[tokio::main]
async fn main() -> laravel_mailgun::Result<()> {
    let domain = std::env::var("MAILGUN_DOMAIN").unwrap_or_default();
    let secret = std::env::var("MAILGUN_SECRET").unwrap_or_default();

    let client = MailgunClient::new(ClientConfig::new(&domain, secret).region(Region::Us))?;
    let message = MailgunMessage::new()
        .from(format!("hello@{domain}").as_str())
        .to("jane@example.com")
        .subject("Hello from Rust")
        .text("Sent with laravel-mailgun.")
        .options(MailgunOptions::new().tag("example").testmode(true));

    let sent = client.send(&message).await?;
    println!("{} {}", sent.id, sent.message);

    Ok(())
}
