# laravel-rust-social

Additional social login providers for [Laravel for Rust](https://laravel.com/rust),
in one crate. Laravel ships Google, GitHub, and Microsoft; this package adds
the rest, so applications don't each write their own drivers.

| Provider | Name | Credentials | Notes |
| --- | --- | --- | --- |
| GitLab | `gitlab` | `GITLAB_CLIENT_ID` / `GITLAB_CLIENT_SECRET` | gitlab.com and self-hosted (`GITLAB_URL`) |
| Discord | `discord` | `DISCORD_CLIENT_ID` / `DISCORD_CLIENT_SECRET` | |
| LINE | `line` | `LINE_CLIENT_ID` / `LINE_CLIENT_SECRET` | Email needs the channel's email permission |
| Amazon | `amazon` | `AMAZON_CLIENT_ID` / `AMAZON_CLIENT_SECRET` | `profile` includes email, which is treated as unverified |

Try the live demo at [laravel-rust-social.invokable.net](https://laravel-rust-social.invokable.net/) — GitLab, Discord, LINE, and Amazon logins are all verified working (Amazon verified on 2026-12-23; its button is currently disabled in the demo because an unused Amazon Developer account can be deleted).

## Installation

```shell
cargo add laravel-rust-social
```

Only compile the providers you use:

```shell
cargo add laravel-rust-social --no-default-features --features gitlab,line
```

Register the service provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_rust_social::SocialServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(SocialServiceProvider);
    })
```

## Usage

Set the provider's credentials in `.env`, register
`https://example.com/auth/{provider}/callback` as the callback URL in the
provider's developer console, and link to `/auth/{provider}/redirect`.
Everything else — routes, finding or creating the user, account linking,
testing with `social::fake()` — works exactly as the
[social login guide](https://github.com/laravel/rust-framework/blob/0.x/docs/social-login.md)
describes, because these are ordinary drivers registered under their names.

An application can override any provider here by registering its own driver
under the same name in `with_services`, which runs after package providers.

### Amazon

Create a security profile in the [Login with Amazon console](https://developer.amazon.com/loginwithamazon/console/site/lwa/overview.html)
with a privacy notice URL. Under **Manage → Web Settings → Edit**, add
`https://example.com/auth/amazon/callback` to **Allowed Return URLs** and save.
Use your application's HTTPS URL in place of `example.com`. Copy the client ID
and secret into `.env`:

```ini
AMAZON_CLIENT_ID=
AMAZON_CLIENT_SECRET=
```

Link to `/auth/amazon/redirect`. The default `profile` scope provides the
user ID, name, and email. Amazon does not document email verification in its
[customer profile](https://developer.amazon.com/docs/login-with-amazon/customer-profile.html),
so the driver treats the email as unverified. `verified_email()` therefore
returns `None`; applications must verify the address separately before using
it for account linking or flows that require a verified email.

## License

MIT
