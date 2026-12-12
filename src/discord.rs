use laravel::auth::social::{self, Driver, Email, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

/// Discord accounts, through OAuth2.
pub struct Discord;

impl Driver for Discord {
    fn authorize_url(&self) -> String {
        "https://discord.com/oauth2/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://discord.com/api/oauth2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["identify", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let user: Value = client::get("https://discord.com/api/users/@me")
            .token(tokens.access_token())
            .ensure_successful()
            .send()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        Ok(profile(&user))
    }
}

/// Maps Discord's `/users/@me` response onto a profile.
fn profile(user: &Value) -> Profile {
    let id = user["id"].as_str().unwrap_or_default().to_owned();
    let avatar = user["avatar"]
        .as_str()
        .map(|hash| format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png"));

    Profile {
        id,
        name: user["global_name"].as_str().map(str::to_owned),
        nickname: user["username"].as_str().map(str::to_owned),
        email: user["email"].as_str().map(|address| Email {
            address: address.to_owned(),
            verified: user["verified"] == true,
        }),
        avatar,
        raw: user.clone(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn maps_the_discord_user() {
        let profile = profile(&json!({
            "id": "80351110224678912",
            "username": "nelly",
            "global_name": "Nelly",
            "avatar": "8342729096ea3675442027381ff50dfe",
            "email": "nelly@example.com",
            "verified": true,
        }));

        assert_eq!(profile.id, "80351110224678912");
        assert_eq!(profile.name.as_deref(), Some("Nelly"));
        assert_eq!(profile.nickname.as_deref(), Some("nelly"));
        assert_eq!(
            profile.avatar.as_deref(),
            Some(
                "https://cdn.discordapp.com/avatars/80351110224678912/8342729096ea3675442027381ff50dfe.png"
            )
        );
        let email = profile.email.expect("email");
        assert_eq!(email.address, "nelly@example.com");
        assert!(email.verified);
    }

    #[test]
    fn unverified_email_stays_unverified() {
        let profile = profile(&json!({
            "id": "1",
            "username": "nelly",
            "email": "nelly@example.com",
            "verified": false,
        }));

        assert!(!profile.email.expect("email").verified);
        assert!(profile.avatar.is_none());
    }
}
