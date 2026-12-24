# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.5] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.4] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.3] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.2] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.1] - 2026-12-02

### Changed

- README states that this is a community package, not an official Laravel package, and links to the full list of OzSuite packages.

## [0.1.0] - 2026-12-02

First release.

### Added

- `mailgun` mail driver for Laravel Rust (`MAIL_MAILER=mailgun`), the counterpart of Laravel's `mailgun` mailer
  built on `symfony/mailgun-mailer`.
- `MailgunServiceProvider`, `MailgunConfig` section (`MAILGUN_DOMAIN`, `MAILGUN_SECRET`, `MAILGUN_ENDPOINT`,
  `MAILGUN_SCHEME`, `MAILGUN_TIMEOUT`) and per-mailer overrides with `MailgunMailer`.
- `MailgunOptions` transport option: tags, custom variables, templates, tracking, scheduling and more.
- 4xx answers are returned as `MailgunRejection` carrying the HTTP response, so queued mail fails without retries
  unless the status is 408, 409 or 429.
- Framework-independent `MailgunClient` and `MailgunMessage` (`--no-default-features`).
