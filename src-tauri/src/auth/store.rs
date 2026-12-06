//! Refresh token storage in the OS secret store only:
//! Windows Credential Manager, macOS Keychain, Linux Secret Service
//! (GNOME Keyring / KWallet). There is deliberately no file fallback.
//!
//! Minecraft access tokens are kept in memory only.

use keyring::Entry;

use crate::error::{AppError, AppResult};

const SERVICE: &str = "dev.torchy.launcher";
const ACCOUNT: &str = "microsoft-refresh-token";

fn entry() -> AppResult<Entry> {
    Entry::new(SERVICE, ACCOUNT).map_err(AppError::from)
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> AppResult<T> + Send + 'static) -> AppResult<T> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
}

pub async fn save_refresh_token(token: String) -> AppResult<()> {
    blocking(move || entry()?.set_password(&token).map_err(AppError::from)).await
}

pub async fn load_refresh_token() -> AppResult<Option<String>> {
    blocking(|| match entry()?.get_password() {
        Ok(t) => Ok(Some(t)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.into()),
    })
    .await
}

pub async fn delete_refresh_token() -> AppResult<()> {
    blocking(|| match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.into()),
    })
    .await
}
