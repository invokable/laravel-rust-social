use laravel::auth::social::{self, Driver, Profile, Tokens};
use laravel::config::Section;

/// GitLab settings. Point `GITLAB_URL` at a self-hosted instance to log in
/// through it instead of gitlab.com.
#[derive(Debug, Clone, Section)]
pub struct GitLabConfig {
    #[env("GITLAB_URL", default = "https://gitlab.com")]
    pub url: String,
}

/// GitLab accounts, through OpenID Connect. Works with gitlab.com and
/// self-hosted instances.
pub struct GitLab {
    /// The server's address, such as `https://gitlab.com`.
    pub url: String,
}

impl GitLab {
    fn base(&self) -> &str {
        self.url.trim_end_matches('/')
    }
}

impl Driver for GitLab {
    fn authorize_url(&self) -> String {
        format!("{}/oauth/authorize", self.base())
    }

    fn token_url(&self) -> String {
        format!("{}/oauth/token", self.base())
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "profile", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        tokens
            .user_info(format!("{}/oauth/userinfo", self.base()))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_follow_the_server_address() {
        let gitlab = GitLab {
            url: "https://gitlab.example.com/".to_owned(),
        };

        assert_eq!(
            gitlab.authorize_url(),
            "https://gitlab.example.com/oauth/authorize"
        );
        assert_eq!(
            gitlab.token_url(),
            "https://gitlab.example.com/oauth/token"
        );
        assert_eq!(gitlab.scopes(), ["openid", "profile", "email"]);
    }
}
