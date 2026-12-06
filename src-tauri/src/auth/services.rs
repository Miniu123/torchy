//! Minecraft services: login with Xbox, game ownership (entitlements) and
//! the player profile.

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::{AppError, AppResult};

pub const LOGIN_URL: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
pub const ENTITLEMENTS_URL: &str = "https://api.minecraftservices.com/entitlements/mcstore";
pub const PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";
/// Mojang's form for allow-listing new Azure apps for the Minecraft API.
pub const APP_REVIEW_URL: &str = "https://aka.ms/mce-reviewappid";

#[derive(Deserialize)]
struct LoginResponse {
    access_token: String,
    expires_in: i64,
}

#[derive(Deserialize)]
struct Entitlements {
    #[serde(default)]
    items: Vec<EntitlementItem>,
}

#[derive(Deserialize)]
struct EntitlementItem {
    name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

pub async fn login_with_xbox(client: &reqwest::Client, user_hash: &str, xsts_token: &str) -> AppResult<(String, i64)> {
    let resp = client
        .post(LOGIN_URL)
        .header("Accept", "application/json")
        .json(&json!({ "identityToken": format!("XBL3.0 x={user_hash};{xsts_token}") }))
        .send()
        .await?;
    match resp.status().as_u16() {
        200 => {
            let r: LoginResponse = resp
                .json()
                .await
                .map_err(|_| AppError::Auth("niepoprawna odpowiedź usług Minecraft.".into()))?;
            Ok((r.access_token, r.expires_in))
        }
        403 => Err(AppError::NotConfigured(format!(
            "Usługi Minecraft odrzuciły tę aplikację (403). Nowe aplikacje Azure muszą zostać zatwierdzone przez Mojang przed użyciem Minecraft API: {APP_REVIEW_URL}"
        ))),
        429 => Err(AppError::Auth("zbyt wiele prób logowania. Spróbuj ponownie za kilka minut.".into())),
        s => Err(AppError::Auth(format!("usługi Minecraft zwróciły błąd {s}."))),
    }
}

pub async fn owns_java_edition(client: &reqwest::Client, mc_token: &str) -> AppResult<bool> {
    let resp = client
        .get(ENTITLEMENTS_URL)
        .bearer_auth(mc_token)
        .header("Accept", "application/json")
        .send()
        .await?;
    if resp.status().as_u16() == 401 {
        return Err(AppError::SessionExpired);
    }
    if !resp.status().is_success() {
        return Err(AppError::Auth(format!("nie udało się sprawdzić dostępu do gry ({}).", resp.status())));
    }
    let e: Entitlements = resp
        .json()
        .await
        .map_err(|_| AppError::Auth("niepoprawna odpowiedź o uprawnieniach.".into()))?;
    Ok(has_java_entitlement(e.items.iter().map(|i| i.name.as_str())))
}

pub fn has_java_entitlement<'a>(names: impl IntoIterator<Item = &'a str>) -> bool {
    names.into_iter().any(|n| n == "product_minecraft" || n == "game_minecraft")
}

/// `Ok(None)` when the account has no Java profile yet.
pub async fn profile(client: &reqwest::Client, mc_token: &str) -> AppResult<Option<Profile>> {
    let resp = client
        .get(PROFILE_URL)
        .bearer_auth(mc_token)
        .header("Accept", "application/json")
        .send()
        .await?;
    match resp.status().as_u16() {
        200 => {
            let p: Profile = resp
                .json()
                .await
                .map_err(|_| AppError::Auth("niepoprawna odpowiedź profilu.".into()))?;
            let valid_name = !p.name.is_empty() && p.name.len() <= 16 && p.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            let valid_id = p.id.len() == 32 && p.id.chars().all(|c| c.is_ascii_hexdigit());
            if !valid_name || !valid_id {
                return Err(AppError::Auth("niepoprawne dane profilu gracza.".into()));
            }
            Ok(Some(p))
        }
        404 => Ok(None),
        401 => Err(AppError::SessionExpired),
        s => Err(AppError::Auth(format!("nie udało się pobrać profilu ({s})."))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entitlement_names() {
        assert!(has_java_entitlement(["product_minecraft", "game_minecraft"]));
        assert!(has_java_entitlement(["game_minecraft"]));
        assert!(!has_java_entitlement(["product_minecraft_bedrock", "game_minecraft_bedrock"]));
        assert!(!has_java_entitlement(Vec::<&str>::new()));
    }
}
