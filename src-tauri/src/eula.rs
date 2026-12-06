//! Minecraft EULA acknowledgement.
//!
//! The launcher does NOT contain or summarise the EULA text. It links to the
//! official, current text and stores only two things locally: that the user
//! confirmed it, and when. Revoking deletes the record. Downloads and launch
//! check this record in the backend, not only in the UI.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::{remove_if_exists, write_json_atomic};
use crate::error::{AppError, AppResult};

/// Official, always-current Minecraft EULA.
pub const EULA_URL: &str = "https://www.minecraft.net/eula";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EulaConsent {
    pub accepted: bool,
    pub accepted_at: Option<DateTime<Utc>>,
}

pub struct EulaStore {
    path: PathBuf,
}

impl EulaStore {
    pub fn new(config_dir: PathBuf) -> Self {
        EulaStore { path: config_dir.join("eula-consent.json") }
    }

    pub fn status(&self) -> EulaConsent {
        std::fs::read(&self.path)
            .ok()
            .and_then(|b| serde_json::from_slice::<EulaConsent>(&b).ok())
            .filter(|c| c.accepted && c.accepted_at.is_some())
            .unwrap_or(EulaConsent { accepted: false, accepted_at: None })
    }

    pub fn accept(&self) -> AppResult<EulaConsent> {
        let consent = EulaConsent { accepted: true, accepted_at: Some(Utc::now()) };
        write_json_atomic(&self.path, &consent)?;
        Ok(consent)
    }

    pub fn revoke(&self) -> AppResult<()> {
        remove_if_exists(&self.path)
    }

    pub fn require(&self) -> AppResult<()> {
        if self.status().accepted {
            Ok(())
        } else {
            Err(AppError::EulaNotAccepted)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_and_revoke() {
        let dir = tempfile::tempdir().unwrap();
        let store = EulaStore::new(dir.path().to_path_buf());
        assert!(!store.status().accepted);
        assert!(store.require().is_err());
        let c = store.accept().unwrap();
        assert!(c.accepted && c.accepted_at.is_some());
        assert!(store.require().is_ok());
        store.revoke().unwrap();
        assert!(store.require().is_err());
    }

    #[test]
    fn tampered_record_is_not_consent() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("eula-consent.json"), br#"{"accepted":true,"acceptedAt":null}"#).unwrap();
        let store = EulaStore::new(dir.path().to_path_buf());
        assert!(!store.status().accepted);
    }
}
