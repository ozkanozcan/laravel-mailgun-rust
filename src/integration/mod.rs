//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::MailgunClient`], [`crate::MailgunMessage`]) never depends on it.

mod config;
mod error;
mod provider;
mod transport;

pub use config::{DRIVER, MailgunConfig, MailgunMailer};
pub use error::MailgunRejection;
pub use provider::{MailgunServiceProvider, register};
pub use transport::MailgunTransport;
