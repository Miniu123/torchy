//! Microsoft → Xbox Live → XSTS → Minecraft sign-in chain.
//!
//! - The password is entered only on Microsoft's page in the system browser.
//! - The Microsoft refresh token is stored in the OS secret store; the
//!   Minecraft access token lives only in memory.
//! - Game ownership is checked through the Minecraft entitlements endpoint
//!   after every sign-in and refresh; without it the game is not launched.

pub mod oauth;
pub mod services;
pub mod store;
pub mod xbox;

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde::Serialize;
use tokio::sync::Notify;

use crate::error::{AppError, AppResult};
use services::Profile;

/// Hosts used by the sign-in chain (also allowed for HTTP redirects).
pub const AUTH_HOSTS: &[&str] = &[
    "login.microsoftonline.com",
    "user.auth.xboxlive.com",
    "xsts.auth.xboxlive.com",
    "api.minecraftservices.com",
];

/// Refresh when the Minecraft token has less than this left.
const REFRESH_MARGIN_MIN: i64 = 10;

pub struct Session {
    pub profile: Profile,
    pub mc_token: String,
    pub expires_at: DateTime<Utc>,
    pub xuid: Option<String>,
    /// Kept in memory so the session can be refreshed even if the OS
    /// secret store is unavailable (then it is simply not persisted).
    refresh_token: Option<String>,
    pub remembered: bool,
    pub keyring_warning: Option<String>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("profile", &self.profile.name)
            .field("expires_at", &self.expires_at)
            .field("tokens", &"[UKRYTO]")
            .finish()
    }
}

impl Session {
    pub fn needs_refresh(&self) -> bool {
        self.expires_at - Utc::now() < ChronoDuration::minutes(REFRESH_MARGIN_MIN)
    }

    pub fn info(&self) -> AccountInfo {
        AccountInfo {
            signed_in: true,
            name: Some(self.profile.name.clone()),
            uuid: Some(self.profile.id.clone()),
            expires_at: Some(self.expires_at),
            remembered: self.remembered,
            warning: self.keyring_warning.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AccountInfo {
    pub signed_in: bool,
    pub name: Option<String>,
    pub uuid: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub remembered: bool,
    pub warning: Option<String>,
}

impl AccountInfo {
    pub fn signed_out(warning: Option<String>) -> Self {
        AccountInfo { warning, ..Default::default() }
    }
}

struct Chain {
    mc_token: String,
    expires_in: i64,
    profile: Profile,
    xuid: Option<String>,
}

async fn minecraft_chain(http: &reqwest::Client, ms_access_token: &str) -> AppResult<Chain> {
    let (user_token, _) = xbox::user_token(http, ms_access_token).await?;
    let xsts = xbox::xsts_token(http, &user_token).await?;
    let (mc_token, expires_in) = services::login_with_xbox(http, &xsts.user_hash, &xsts.token).await?;
    if !services::owns_java_edition(http, &mc_token).await? {
        return Err(AppError::NoOwnership);
    }
    let profile = services::profile(http, &mc_token).await?.ok_or_else(|| {
        AppError::Auth(
            "konto ma dostęp do gry, ale nie ma jeszcze profilu Java (nazwy gracza). Utwórz go na minecraft.net i spróbuj ponownie."
                .into(),
        )
    })?;
    Ok(Chain { mc_token, expires_in, profile, xuid: xsts.xuid })
}

async fn build_session(http: &reqwest::Client, tokens: oauth::MsTokens, previous_refresh: Option<String>) -> AppResult<Session> {
    let chain = minecraft_chain(http, &tokens.access_token).await?;
    // Refresh tokens rotate: persist the newest one.
    let refresh_token = tokens.refresh_token.or(previous_refresh);
    let (remembered, keyring_warning) = match &refresh_token {
        Some(rt) => match store::save_refresh_token(rt.clone()).await {
            Ok(()) => (true, None),
            Err(e) => (
                false,
                Some(format!("{e} Sesja nie zostanie zapamiętana po zamknięciu launchera.")),
            ),
        },
        None => (false, None),
    };
    Ok(Session {
        profile: chain.profile,
        mc_token: chain.mc_token,
        expires_at: Utc::now() + ChronoDuration::seconds(chain.expires_in.clamp(60, 86_400 * 2)),
        xuid: chain.xuid,
        refresh_token,
        remembered,
        keyring_warning,
    })
}

/// Interactive sign-in via the system browser.
pub async fn sign_in(
    http: &reqwest::Client,
    client_id: &str,
    open_browser: impl FnOnce(&str) -> AppResult<()>,
    cancel: &Notify,
) -> AppResult<Session> {
    let pkce = oauth::pkce();
    let state = {
        use base64::Engine;
        use rand::RngCore;
        let mut b = [0u8; 32];
        rand::rngs::OsRng.fill_bytes(&mut b);
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
    };
    let loopback = oauth::Loopback::bind().await?;
    let redirect_uri = loopback.redirect_uri();
    open_browser(&oauth::authorize_url(client_id, &redirect_uri, &pkce.challenge, &state))?;

    let code = tokio::select! {
        r = loopback.wait_for_code(&state) => r?,
        _ = cancel.notified() => return Err(AppError::Auth("anulowano logowanie.".into())),
    };
    let tokens = oauth::exchange_code(http, client_id, &code, &redirect_uri, &pkce.verifier).await?;
    build_session(http, tokens, None).await
}

/// Restore a session from the stored refresh token (app start).
pub async fn restore(http: &reqwest::Client, client_id: &str) -> AppResult<Option<Session>> {
    let Some(rt) = store::load_refresh_token().await? else {
        return Ok(None);
    };
    refresh_with(http, client_id, rt).await.map(Some)
}

/// Refresh an existing session (token about to expire).
pub async fn refresh_session(http: &reqwest::Client, client_id: &str, session: &Session) -> AppResult<Session> {
    let rt = session.refresh_token.clone().ok_or(AppError::SessionExpired)?;
    refresh_with(http, client_id, rt).await
}

async fn refresh_with(http: &reqwest::Client, client_id: &str, rt: String) -> AppResult<Session> {
    match oauth::refresh(http, client_id, &rt).await {
        Ok(tokens) => build_session(http, tokens, Some(rt)).await,
        Err(AppError::SessionExpired) => {
            let _ = store::delete_refresh_token().await;
            Err(AppError::SessionExpired)
        }
        Err(e) => Err(e),
    }
}

pub async fn sign_out() -> AppResult<()> {
    store::delete_refresh_token().await
}
