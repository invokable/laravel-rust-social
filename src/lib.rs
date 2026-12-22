//! Additional social login providers for Laravel for Rust.
//!
//! Laravel ships Google, GitHub, and Microsoft drivers. This package adds
//! more providers in one crate; enable only the ones you use through Cargo
//! features (`gitlab`, `discord`, `line`, `amazon`; all are on by default).
//!
//! Register the service provider in `src/app.rs`, and the providers become
//! available to the usual social login routes:
//!
//! ```ignore
//! use laravel::Application;
//! use laravel_rust_social::SocialServiceProvider;
//!
//! Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SocialServiceProvider);
//!     })
//!     // ...
//! ```
//!
//! Then set each provider's credentials in `.env`, such as
//! `GITLAB_CLIENT_ID` and `GITLAB_CLIENT_SECRET`, and link to
//! `/auth/gitlab/redirect` as the social login guide describes. The
//! callback URL to register with the provider is
//! `https://example.com/auth/{provider}/callback`.
//!
//! An application can always override a provider from this package by
//! registering its own driver under the same name in `with_services`,
//! which runs after every package provider.

#[cfg(feature = "amazon")]
mod amazon;
#[cfg(feature = "discord")]
mod discord;
#[cfg(feature = "gitlab")]
mod gitlab;
#[cfg(feature = "line")]
mod line;

#[cfg(feature = "amazon")]
pub use amazon::Amazon;
#[cfg(feature = "discord")]
pub use discord::Discord;
#[cfg(feature = "gitlab")]
pub use gitlab::{GitLab, GitLabConfig};
#[cfg(feature = "line")]
pub use line::Line;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers this package's social login providers.
pub struct SocialServiceProvider;

impl ServiceProvider for SocialServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, #[allow(unused_variables)] app: &mut Registrar) {
        #[cfg(feature = "gitlab")]
        app.social().extend("gitlab", |config| GitLab {
            url: config.section::<GitLabConfig>().url.clone(),
        });

        #[cfg(feature = "discord")]
        app.social().extend("discord", |_config| Discord);

        #[cfg(feature = "line")]
        app.social().extend("line", |_config| Line);

        #[cfg(feature = "amazon")]
        app.social().extend("amazon", |_config| Amazon);
    }
}
