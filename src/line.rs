use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
use serde_json::Value;

/// LINE accounts, through LINE Login (OpenID Connect).
///
/// The `email` scope needs the email permission enabled on the LINE Login
/// channel; without it, profiles simply have no email address. LINE
/// verifies the address before issuing it, so it is marked verified.
pub struct Line;

impl Driver for Line {
    fn authorize_url(&self) -> String {
        "https://access.line.me/oauth2/v2.1/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://api.line.me/oauth2/v2.1/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["profile", "openid", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let claims = tokens.id_token()?;
        let issuer = claims["iss"].as_str();
        if issuer != Some("https://access.line.me") {
            return Err(social::Error::Provider(format!(
                "LINE's ID token has an unexpected `iss`: {}",
                issuer.unwrap_or("none")
            )));
        }

        Ok(profile(&claims))
    }
}

/// Maps LINE's ID token claims onto a profile.
fn profile(claims: &Value) -> Profile {
    Profile {
        id: claims["sub"].as_str().unwrap_or_default().to_owned(),
        name: claims["name"].as_str().map(str::to_owned),
        nickname: None,
        email: claims["email"].as_str().map(|address| Email {
            address: address.to_owned(),
            verified: true,
        }),
        avatar: claims["picture"].as_str().map(str::to_owned),
        raw: claims.clone(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn maps_the_id_token_claims() {
        let profile = profile(&json!({
            "iss": "https://access.line.me",
            "sub": "U1234567890abcdef1234567890abcdef",
            "name": "Brown",
            "picture": "https://profile.line-scdn.net/abcdefghijklmn",
            "email": "brown@example.com",
        }));

        assert_eq!(profile.id, "U1234567890abcdef1234567890abcdef");
        assert_eq!(profile.name.as_deref(), Some("Brown"));
        assert_eq!(
            profile.avatar.as_deref(),
            Some("https://profile.line-scdn.net/abcdefghijklmn")
        );
        let email = profile.email.expect("email");
        assert_eq!(email.address, "brown@example.com");
        assert!(email.verified);
    }

    #[test]
    fn email_is_optional() {
        let profile = profile(&json!({
            "iss": "https://access.line.me",
            "sub": "U1234567890abcdef1234567890abcdef",
            "name": "Brown",
        }));

        assert!(profile.email.is_none());
    }
}
