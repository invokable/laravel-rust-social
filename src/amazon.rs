use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

/// Amazon accounts, through Login with Amazon.
pub struct Amazon;

impl Driver for Amazon {
    fn authorize_url(&self) -> String {
        "https://www.amazon.com/ap/oa".to_owned()
    }

    fn token_url(&self) -> String {
        "https://api.amazon.com/auth/o2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["profile"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let user: Value = client::get("https://api.amazon.com/user/profile")
            .token(tokens.access_token())
            .ensure_successful()
            .send()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        Ok(profile(&user))
    }
}

/// Maps Amazon's customer profile response onto a profile.
fn profile(user: &Value) -> Profile {
    Profile {
        id: user["user_id"].as_str().unwrap_or_default().to_owned(),
        name: user["name"].as_str().map(str::to_owned),
        nickname: None,
        email: user["email"].as_str().map(|address| Email {
            address: address.to_owned(),
            verified: false,
        }),
        avatar: None,
        raw: user.clone(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn urls_and_scopes_match_login_with_amazon() {
        assert_eq!(Amazon.authorize_url(), "https://www.amazon.com/ap/oa");
        assert_eq!(Amazon.token_url(), "https://api.amazon.com/auth/o2/token");
        assert_eq!(Amazon.scopes(), ["profile"]);
    }

    #[test]
    fn maps_the_amazon_user() {
        let user = json!({
            "user_id": "amzn1.account.example",
            "name": "Jane Doe",
            "email": "jane@example.com",
            "postal_code": "98101",
        });
        let profile = profile(&user);

        assert_eq!(profile.id, "amzn1.account.example");
        assert_eq!(profile.name.as_deref(), Some("Jane Doe"));
        assert!(profile.nickname.is_none());
        assert!(profile.avatar.is_none());
        assert_eq!(profile.raw, user);
        let email = profile.email.expect("email");
        assert_eq!(email.address, "jane@example.com");
        assert!(!email.verified);
    }

    #[test]
    fn email_and_name_are_optional() {
        let profile = profile(&json!({ "user_id": "amzn1.account.example" }));

        assert_eq!(profile.id, "amzn1.account.example");
        assert!(profile.name.is_none());
        assert!(profile.email.is_none());
    }
}
