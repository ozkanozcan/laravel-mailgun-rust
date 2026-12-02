//! The Laravel Rust integration: provider, config section, container and the `mailgun` mail driver,
//! sending through the framework's own mailer against a local wiremock server.
#![cfg(feature = "laravel")]

mod support;

use std::error::Error as _;

use laravel::config::Env;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client;
use laravel::mail::{self, Attachment, Message};
use laravel::testing::prelude::*;
use laravel_mailgun::{
    MailgunClient, MailgunConfig, MailgunMailer, MailgunOptions, MailgunRejection, MailgunServiceProvider, Tracking,
};
use serde_json::json;
use support::{parts, values};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "key-supersecret";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(MailgunServiceProvider);
        })
        .with_envs([
            ("MAIL_MAILER", "mailgun"),
            ("MAIL_FROM_ADDRESS", "hello@mg.example.com"),
            ("MAIL_FROM_NAME", "Acme"),
            ("MAILGUN_DOMAIN", "mg.example.com"),
            ("MAILGUN_SECRET", KEY),
        ])
}

fn mocked(server: &MockServer) -> ApplicationBuilder {
    configure()
        .with_env("MAILGUN_SCHEME", "http")
        .with_env("MAILGUN_ENDPOINT", server.uri().trim_start_matches("http://"))
}

fn accepted() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "id": "<20260101120000.1.ABC@mg.example.com>",
        "message": "Queued. Thank you."
    }))
}

#[laravel::test]
async fn the_config_section_reads_the_laravel_environment_variables() {
    let app = configure()
        .with_envs([
            ("MAILGUN_ENDPOINT", "api.eu.mailgun.net"),
            ("MAILGUN_SCHEME", "http"),
            ("MAILGUN_TIMEOUT", "5"),
        ])
        .create();

    let section = app.config().section::<MailgunConfig>().clone();
    let settings = section.client_config();

    assert_eq!(settings.domain, "mg.example.com");
    assert_eq!(settings.secret, KEY);
    assert_eq!(settings.endpoint, "api.eu.mailgun.net");
    assert_eq!(settings.scheme, "http");
    assert_eq!(settings.timeout.as_secs(), 5);
    assert!(!format!("{section:?}").contains(KEY));
}

#[laravel::test]
async fn the_config_section_has_the_laravel_defaults() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(MailgunServiceProvider);
        })
        .create();

    let settings = app.config().section::<MailgunConfig>().client_config();

    assert_eq!(settings.domain, "");
    assert_eq!(settings.secret, "");
    assert_eq!(settings.endpoint, "api.mailgun.net");
    assert_eq!(settings.scheme, "https");
    assert_eq!(settings.timeout.as_secs(), 30);
}

#[laravel::test]
async fn the_client_is_resolved_from_the_container() {
    let app = configure().create();

    let client = app.resolve::<MailgunClient>().await;

    assert_eq!(client.config().domain, "mg.example.com");
    assert!(!format!("{client:?}").contains(KEY));
}

#[laravel::test]
async fn the_mailgun_mailer_sends_a_message_with_every_field() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v3/mg.example.com/messages"))
        .and(header("authorization", "Basic YXBpOmtleS1zdXBlcnNlY3JldA=="))
        .respond_with(accepted())
        .expect(1)
        .mount(&server)
        .await;
    let app = mocked(&server).create();

    let sent = app
        .scope(async || {
            mail::to(("jane@example.com", "Jane Doe"))
                .cc("cc@example.com")
                .bcc("bcc@example.com")
                .send(
                    Message::new()
                        .reply_to("support@example.com")
                        .subject("Welcome to Acme")
                        .text("Plain body")
                        .html("<p>Rich body</p>")
                        .header("X-Entity-Ref-ID", "42")
                        .tag("category", "welcome")
                        .attach(Attachment::from_bytes(b"%PDF".to_vec(), "terms.pdf"))
                        .embed(
                            "logo",
                            Attachment::from_bytes(b"PNG".to_vec(), "logo.png").content_type("image/png"),
                        )
                        .with(
                            MailgunOptions::new()
                                .tag("onboarding")
                                .tracking(Tracking::No)
                                .testmode(true),
                        ),
                )
                .await
        })
        .await
        .unwrap();

    assert_eq!(sent.id(), Some("<20260101120000.1.ABC@mg.example.com>"));

    let requests = server.received_requests().await.unwrap();
    let form = parts(&requests[0]);
    assert_eq!(values(&form, "from"), ["Acme <hello@mg.example.com>"]);
    assert_eq!(values(&form, "to"), ["Jane Doe <jane@example.com>"]);
    assert_eq!(values(&form, "cc"), ["cc@example.com"]);
    assert_eq!(values(&form, "bcc"), ["bcc@example.com"]);
    assert_eq!(values(&form, "h:Reply-To"), ["support@example.com"]);
    assert_eq!(values(&form, "subject"), ["Welcome to Acme"]);
    assert_eq!(values(&form, "text"), ["Plain body"]);
    assert!(values(&form, "html")[0].contains("Rich body"));
    assert_eq!(values(&form, "h:X-Entity-Ref-ID"), ["42"]);
    assert_eq!(values(&form, "v:category"), ["welcome"]);
    assert_eq!(values(&form, "o:tag"), ["onboarding"]);
    assert_eq!(values(&form, "o:tracking"), ["no"]);
    assert_eq!(values(&form, "o:testmode"), ["yes"]);

    let attachment = form.iter().find(|part| part.name == "attachment").unwrap();
    assert_eq!(attachment.filename.as_deref(), Some("terms.pdf"));
    assert_eq!(attachment.body, b"%PDF");
    let inline = form.iter().find(|part| part.name == "inline").unwrap();
    assert_eq!(inline.filename.as_deref(), Some("logo"));
    assert_eq!(inline.content_type.as_deref(), Some("image/png"));
    assert_eq!(inline.body, b"PNG");
}

#[laravel::test]
async fn a_4xx_answer_is_a_rejection_that_carries_the_http_response() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(json!({ "message": "'to' parameter is not a valid address." })),
        )
        .mount(&server)
        .await;
    let app = mocked(&server).create();

    let error = app
        .scope(async || {
            mail::to("jane@example.com")
                .send(Message::new().subject("Hi").text("Body"))
                .await
        })
        .await
        .unwrap_err();

    let rejection = error.downcast_ref::<MailgunRejection>().expect("a MailgunRejection");
    assert_eq!(rejection.status(), 400);
    assert_eq!(rejection.message(), "'to' parameter is not a valid address.");
    // The queue reads the HTTP response from the error chain to fail the job without a retry.
    let response = rejection
        .source()
        .and_then(|source| source.downcast_ref::<client::Error>());
    assert!(matches!(response, Some(client::Error::Status(response)) if response.status() == 400));
    assert!(!format!("{error:?}").contains(KEY));
    assert!(!error.to_string().contains(KEY));
}

#[laravel::test]
async fn a_5xx_answer_is_also_a_rejection_with_its_status() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;
    let app = mocked(&server).create();

    let error = app
        .scope(async || {
            mail::to("jane@example.com")
                .send(Message::new().subject("Hi").text("Body"))
                .await
        })
        .await
        .unwrap_err();

    assert_eq!(
        error.downcast_ref::<MailgunRejection>().map(MailgunRejection::status),
        Some(503)
    );
}

#[laravel::test]
async fn a_missing_key_fails_the_send_without_calling_mailgun() {
    let server = MockServer::start().await;
    let app = mocked(&server).with_env("MAILGUN_SECRET", "").create();

    let error = app
        .scope(async || {
            mail::to("jane@example.com")
                .send(Message::new().subject("Hi").text("Body"))
                .await
        })
        .await
        .unwrap_err();

    assert!(server.received_requests().await.unwrap().is_empty());
    assert!(error.to_string().contains("MAILGUN_SECRET") || format!("{error:?}").contains("MAILGUN_SECRET"));
}

#[laravel::test]
async fn a_mailer_can_override_the_domain_and_endpoint() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v3/mg.example.eu/messages"))
        .respond_with(accepted())
        .expect(1)
        .mount(&server)
        .await;
    let endpoint = server.uri().trim_start_matches("http://").to_owned();
    let app = configure()
        .with_config(move |config, _: &Env| {
            config.mail.add_mailer(
                "eu",
                MailgunMailer::new()
                    .domain("mg.example.eu")
                    .endpoint(endpoint.clone())
                    .scheme("http"),
            );
        })
        .create();

    app.scope(async || {
        mail::mailer("eu")
            .to("jane@example.com")
            .send(Message::new().subject("Hi").text("Body"))
            .await
    })
    .await
    .unwrap();
}

#[test]
fn the_mailer_settings_redact_the_key() {
    let mailer = MailgunMailer::new().secret(KEY).domain("mg.example.eu");

    assert!(!format!("{mailer:?}").contains(KEY));
}
