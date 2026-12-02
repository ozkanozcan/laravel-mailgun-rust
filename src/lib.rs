//! Mailgun mail transport for [Laravel Rust](https://laravel.com/rust).
//!
//! It is the counterpart of `symfony/mailgun-mailer` as used by Laravel's `mailgun` mailer: the
//! same settings (`MAILGUN_DOMAIN`, `MAILGUN_SECRET`, `MAILGUN_ENDPOINT`, `MAILGUN_SCHEME`), the
//! same Mailgun HTTP API (`POST /v3/{domain}/messages`, basic auth `api:<key>`).
//!
//! The crate has two layers:
//!
//! - The **core** ([`MailgunClient`], [`MailgunMessage`], [`MailgunOptions`], [`Error`]) does not
//!   depend on any framework and compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds [`integration`]: the config section, the
//!   [`MailgunServiceProvider`] and the `mailgun` mail driver ([`MailgunTransport`]).
//!
//! The API key is never logged and never appears in errors or `Debug` output.

mod client;
mod config;
mod error;
mod message;
mod options;

#[cfg(feature = "laravel")]
pub mod integration;

pub use client::{MailgunClient, Sent};
pub use config::{ClientConfig, DEFAULT_ENDPOINT, EU_ENDPOINT, Region};
pub use error::{ApiError, Error, Result};
pub use message::{Address, Attachment, MailgunMessage};
pub use options::{MailgunOptions, Tracking};

#[cfg(feature = "laravel")]
pub use integration::{
    DRIVER, MailgunConfig, MailgunMailer, MailgunRejection, MailgunServiceProvider, MailgunTransport, register,
};
