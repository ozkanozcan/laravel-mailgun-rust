use ::laravel::config::mail::{CustomMailer, MailerConfig};
use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;
use ::laravel::mail::{Drivers, MailerDefinition};

use crate::client::MailgunClient;
use crate::error::Error;
use crate::integration::config::{DRIVER, MailgunConfig, MailgunMailer};
use crate::integration::transport::MailgunTransport;

/// Registers the `mailgun` config section, the `mailgun` mail driver and mailer, and a
/// [`MailgunClient`] singleton.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_mailgun::MailgunServiceProvider);
/// })
/// ```
///
/// The provider adds a mailer named `mailgun`, so `MAIL_MAILER=mailgun` sends all email through
/// Mailgun. It does not change the default mailer itself. Resolve the client anywhere with
/// `laravel::resolve::<MailgunClient>().await?` or `Inject<MailgunClient>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MailgunServiceProvider;

impl ServiceProvider for MailgunServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        config.mail.add_mailer(DRIVER, MailerConfig::custom(DRIVER));
    }

    fn register(&self, app: &mut Registrar) {
        register(app.mail());

        app.singleton(async |app| {
            let settings = app.config().section::<MailgunConfig>();

            MailgunClient::new(settings.client_config()).map_err(failure)
        });
    }
}

/// Registers only the `mailgun` mail driver, for an application that configures everything else
/// itself.
pub fn register(drivers: &mut Drivers) {
    drivers.extend(DRIVER, async |app, definition| {
        let section = app.config().section::<MailgunConfig>();
        let config = mailer_settings(&definition).apply(section);

        MailgunTransport::new(config).map_err(failure)
    });
}

/// The mailer's own settings, or none for a mailer configured without them.
fn mailer_settings(definition: &MailerDefinition) -> MailgunMailer {
    if let MailerConfig::Custom(CustomMailer { settings: None, .. }) = definition.config() {
        return MailgunMailer::default();
    }

    definition.settings::<MailgunMailer>().cloned().unwrap_or_default()
}

fn failure(error: Error) -> ::laravel::Error {
    ::laravel::Error::new(500, error)
}
