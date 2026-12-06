//! Xbox Live user token and XSTS token for Minecraft services.

use serde::Deserialize;
use serde_json::json;

use crate::error::{AppError, AppResult};

pub const USER_AUTH_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
pub const XSTS_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
pub const MINECRAFT_RELYING_PARTY: &str = "rp://api.minecraftservices.com/";

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XblResponse {
    token: String,
    display_claims: DisplayClaims,
}

#[derive(Deserialize)]
struct DisplayClaims {
    xui: Vec<Xui>,
}

#[derive(Deserialize)]
struct Xui {
    uhs: String,
    #[serde(default)]
    xid: Option<String>,
}

#[derive(Deserialize)]
struct XstsError {
    #[serde(rename = "XErr", default)]
    xerr: Option<u64>,
}

pub struct XstsToken {
    pub token: String,
    pub user_hash: String,
    pub xuid: Option<String>,
}

pub async fn user_token(client: &reqwest::Client, ms_access_token: &str) -> AppResult<(String, String)> {
    let body = json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={ms_access_token}"),
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT",
    });
    let resp = client
        .post(USER_AUTH_URL)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await?;
    if !resp.status().is_success() {
        return Err(AppError::Auth(format!("Xbox Live odrzucił logowanie ({}).", resp.status())));
    }
    let r: XblResponse = resp
        .json()
        .await
        .map_err(|_| AppError::Auth("niepoprawna odpowiedź Xbox Live.".into()))?;
    let uhs = r
        .display_claims
        .xui
        .first()
        .map(|x| x.uhs.clone())
        .ok_or_else(|| AppError::Auth("brak identyfikatora użytkownika Xbox.".into()))?;
    Ok((r.token, uhs))
}

pub fn xerr_message(code: u64) -> String {
    match code {
        2148916227 => "To konto zostało zablokowane w usłudze Xbox.".into(),
        2148916233 => "To konto Microsoft nie ma profilu Xbox. Zaloguj się raz na minecraft.net lub xbox.com, aby go utworzyć, i spróbuj ponownie.".into(),
        2148916235 => "Usługa Xbox Live nie jest dostępna w Twoim kraju.".into(),
        2148916236 | 2148916237 => "Konto wymaga weryfikacji wieku na stronie Xbox.".into(),
        2148916238 => "To konto należy do osoby niepełnoletniej i musi zostać dodane do rodziny Microsoft przez osobę dorosłą.".into(),
        other => format!("Xbox Live odmówił dostępu (kod {other})."),
    }
}

pub async fn xsts_token(client: &reqwest::Client, user_token: &str) -> AppResult<XstsToken> {
    let body = json!({
        "Properties": { "SandboxId": "RETAIL", "UserTokens": [user_token] },
        "RelyingParty": MINECRAFT_RELYING_PARTY,
        "TokenType": "JWT",
    });
    let resp = client
        .post(XSTS_URL)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await?;
    let status = resp.status();
    if status.as_u16() == 401 {
        let err: XstsError = resp.json().await.unwrap_or(XstsError { xerr: None });
        return Err(AppError::Auth(match err.xerr {
            Some(code) => xerr_message(code),
            None => "Xbox Live odmówił dostępu.".into(),
        }));
    }
    if !status.is_success() {
        return Err(AppError::Auth(format!("Xbox Live (XSTS) zwrócił błąd {status}.")));
    }
    let r: XblResponse = resp
        .json()
        .await
        .map_err(|_| AppError::Auth("niepoprawna odpowiedź XSTS.".into()))?;
    let xui = r
        .display_claims
        .xui
        .into_iter()
        .next()
        .ok_or_else(|| AppError::Auth("brak identyfikatora użytkownika Xbox.".into()))?;
    Ok(XstsToken { token: r.token, user_hash: xui.uhs, xuid: xui.xid })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xerr_messages() {
        assert!(xerr_message(2148916233).contains("profilu Xbox"));
        assert!(xerr_message(2148916238).contains("rodziny"));
        assert!(xerr_message(1).contains("kod 1"));
    }
}
