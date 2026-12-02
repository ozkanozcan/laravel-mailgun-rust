//! The framework-independent client against a local wiremock server, never the real Mailgun.

mod support;

use std::time::Duration;

use laravel_mailgun::{
    Address, ApiError, Attachment, ClientConfig, Error, MailgunClient, MailgunMessage, MailgunOptions, Region, Tracking,
};
use serde_json::json;
use support::{parts, values};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "key-supersecret";

fn config(server: &MockServer) -> ClientConfig {
    ClientConfig::new("mg.example.com", KEY)
        .scheme("http")
        .endpoint(server.uri().trim_start_matches("http://"))
}

fn accepted() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "id": "<20260101120000.1.ABC@mg.example.com>",
        "message": "Queued. Thank you."
    }))
}

fn simple() -> MailgunMessage {
    MailgunMessage::new()
        .from(("billing@mg.example.com", "Acme Billing"))
        .to("jane@example.com")
        .subject("Your invoice")
        .text("Plain")
        .html("<p>Rich</p>")
}

#[tokio::test]
async fn it_posts_a_multipart_form_with_basic_auth_to_the_domain_messages_endpoint() {
    let server = MockServer::start().await;
    // base64("api:key-supersecret")
    Mock::given(method("POST"))
        .and(path("/v3/mg.example.com/messages"))
        .and(header("authorization", "Basic YXBpOmtleS1zdXBlcnNlY3JldA=="))
        .respond_with(accepted())
        .expect(1)
        .mount(&server)
        .await;

    let sent = MailgunClient::new(config(&server))
        .unwrap()
        .send(&simple())
        .await
        .unwrap();

    assert_eq!(sent.id, "<20260101120000.1.ABC@mg.example.com>");
    assert_eq!(sent.message, "Queued. Thank you.");

    let requests = server.received_requests().await.unwrap();
    let form = parts(&requests[0]);
    assert_eq!(values(&form, "from"), ["Acme Billing <billing@mg.example.com>"]);
    assert_eq!(values(&form, "to"), ["jane@example.com"]);
    assert_eq!(values(&form, "subject"), ["Your invoice"]);
    assert_eq!(values(&form, "text"), ["Plain"]);
    assert_eq!(values(&form, "html"), ["<p>Rich</p>"]);
}

#[tokio::test]
async fn it_sends_recipients_headers_tags_options_and_attachments() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(accepted())
        .mount(&server)
        .await;

    let message = simple()
        .to(Address::named("john@example.com", "John \"JJ\" Doe"))
        .cc("cc@example.com")
        .bcc("bcc@example.com")
        .reply_to(("support@example.com", "Support"))
        .header("X-Entity-Ref-ID", "42")
        .attach(Attachment::new("invoice.pdf", "application/pdf", b"%PDF-1.4".to_vec()))
        .attach(Attachment::inline("logo", "image/png", b"PNG".to_vec()))
        .options(
            MailgunOptions::new()
                .tag("invoice")
                .tag("billing")
                .variable("order", "7")
                .tracking(Tracking::HtmlOnly)
                .tracking_opens(false)
                .testmode(true)
                .template("welcome")
                .template_variable("name", "Jane")
                .field("o:archive-to", "https://example.com/archive"),
        );
    MailgunClient::new(config(&server))
        .unwrap()
        .send(&message)
        .await
        .unwrap();

    let requests = server.received_requests().await.unwrap();
    let form = parts(&requests[0]);
    assert_eq!(
        values(&form, "to"),
        ["jane@example.com", "\"John \\\"JJ\\\" Doe\" <john@example.com>"]
    );
    assert_eq!(values(&form, "cc"), ["cc@example.com"]);
    assert_eq!(values(&form, "bcc"), ["bcc@example.com"]);
    assert_eq!(values(&form, "h:Reply-To"), ["Support <support@example.com>"]);
    assert_eq!(values(&form, "h:X-Entity-Ref-ID"), ["42"]);
    assert_eq!(values(&form, "o:tag"), ["invoice", "billing"]);
    assert_eq!(values(&form, "v:order"), ["7"]);
    assert_eq!(values(&form, "o:tracking"), ["htmlonly"]);
    assert_eq!(values(&form, "o:tracking-opens"), ["no"]);
    assert_eq!(values(&form, "o:testmode"), ["yes"]);
    assert_eq!(values(&form, "template"), ["welcome"]);
    assert_eq!(values(&form, "t:variables"), [r#"{"name":"Jane"}"#]);
    assert_eq!(values(&form, "o:archive-to"), ["https://example.com/archive"]);

    let attachment = form.iter().find(|part| part.name == "attachment").unwrap();
    assert_eq!(attachment.filename.as_deref(), Some("invoice.pdf"));
    assert_eq!(attachment.content_type.as_deref(), Some("application/pdf"));
    assert_eq!(attachment.body, b"%PDF-1.4");

    let inline = form.iter().find(|part| part.name == "inline").unwrap();
    assert_eq!(inline.filename.as_deref(), Some("logo"));
    assert_eq!(inline.content_type.as_deref(), Some("image/png"));
    assert_eq!(inline.body, b"PNG");
}

#[tokio::test]
async fn the_eu_region_uses_the_eu_host() {
    let config = ClientConfig::new("mg.example.eu", KEY).region(Region::Eu);

    assert_eq!(
        config.messages_url().unwrap(),
        "https://api.eu.mailgun.net/v3/mg.example.eu/messages"
    );
    assert_eq!(
        ClientConfig::new("mg.example.com", KEY).messages_url().unwrap(),
        "https://api.mailgun.net/v3/mg.example.com/messages"
    );
}

#[tokio::test]
async fn a_4xx_answer_becomes_a_permanent_api_error_with_mailgun_s_message() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(json!({ "message": "to parameter is not a valid address." })),
        )
        .mount(&server)
        .await;

    let error = MailgunClient::new(config(&server))
        .unwrap()
        .send(&simple())
        .await
        .unwrap_err();

    let Error::Api(api) = &error else { panic!("{error:?}") };
    assert_eq!(api.status(), 400);
    assert_eq!(api.message(), "to parameter is not a valid address.");
    assert!(api.is_permanent());
    assert_eq!(error.status(), Some(400));
}

#[tokio::test]
async fn a_plain_text_401_is_reported_without_the_key() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(401).set_body_string("Forbidden"))
        .mount(&server)
        .await;

    let error = MailgunClient::new(config(&server))
        .unwrap()
        .send(&simple())
        .await
        .unwrap_err();

    assert!(matches!(&error, Error::Api(api) if api.is_unauthorized() && api.message() == "Forbidden"));
    assert!(!error.to_string().contains(KEY));
    assert!(!format!("{error:?}").contains(KEY));
}

#[test]
fn only_some_4xx_errors_are_permanent() {
    assert!(ApiError::new(422, "x").is_permanent());
    assert!(!ApiError::new(429, "x").is_permanent());
    assert!(!ApiError::new(408, "x").is_permanent());
    assert!(!ApiError::new(409, "x").is_permanent());
    assert!(!ApiError::new(500, "x").is_permanent());
    assert!(ApiError::new(429, "x").is_rate_limit());
}

#[tokio::test]
async fn a_5xx_answer_is_an_api_error_and_not_permanent() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let error = MailgunClient::new(config(&server))
        .unwrap()
        .send(&simple())
        .await
        .unwrap_err();

    assert!(matches!(&error, Error::Api(api) if api.status() == 503 && !api.is_permanent()));
}

#[tokio::test]
async fn an_unexpected_success_body_is_a_response_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_string("ok"))
        .mount(&server)
        .await;

    let error = MailgunClient::new(config(&server))
        .unwrap()
        .send(&simple())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::Response(_)));
}

#[tokio::test]
async fn a_slow_answer_times_out_as_an_http_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(accepted().set_delay(Duration::from_millis(500)))
        .mount(&server)
        .await;

    let error = MailgunClient::new(config(&server).timeout(Duration::from_millis(50)))
        .unwrap()
        .send(&simple())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::Http(_)));
}

#[tokio::test]
async fn an_incomplete_message_never_reaches_mailgun() {
    let server = MockServer::start().await;
    let client = MailgunClient::new(config(&server)).unwrap();

    let no_sender = MailgunMessage::new().to("a@example.com");
    let no_recipient = MailgunMessage::new().from("a@example.com");
    let injected = simple().header("X-Test", "a\r\nBcc: evil@example.com");

    for message in [no_sender, no_recipient, injected] {
        assert!(matches!(client.send(&message).await, Err(Error::Message(_))));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[test]
fn unusable_settings_are_rejected_and_the_key_is_redacted() {
    assert!(matches!(
        MailgunClient::new(ClientConfig::new("", KEY)),
        Err(Error::Config(_))
    ));
    assert!(matches!(
        MailgunClient::new(ClientConfig::new("mg.example.com", "")),
        Err(Error::Config(_))
    ));
    assert!(matches!(
        MailgunClient::new(ClientConfig::new("mg.example.com", KEY).scheme("ftp")),
        Err(Error::Config(_))
    ));
    assert!(matches!(
        MailgunClient::new(ClientConfig::new("mg.example.com", KEY).endpoint("https://api.mailgun.net")),
        Err(Error::Config(_))
    ));

    let client = MailgunClient::new(ClientConfig::new("mg.example.com", KEY)).unwrap();
    assert!(!format!("{client:?}").contains(KEY));
    assert!(!format!("{:?}", client.config()).contains(KEY));
}
