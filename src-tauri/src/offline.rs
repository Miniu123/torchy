//! Offline alts: extra player names for an owner of Minecraft: Java Edition.
//!
//! An alt is only a different name with the standard offline UUID. It is used
//! only when a Microsoft account with a verified copy of the game is signed in
//! (the backend checks the session before every launch), so it is not a way to
//! play without owning the game. The game gets no Microsoft token for an alt:
//! it works in singleplayer, LAN and on servers with `online-mode=false`, and
//! regular (online-mode) servers refuse it.

use md5::{Digest, Md5};

use crate::error::{AppError, AppResult};

pub const MAX_ALTS: usize = 20;

/// Minecraft player names: 3–16 characters, letters, digits and `_`.
pub fn validate_alt_name(name: &str) -> AppResult<()> {
    let ok = (3..=16).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if ok {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "Niepoprawna nazwa konta offline: {name:?}. Dozwolone 3–16 znaków: litery, cyfry i _."
        )))
    }
}

/// The UUID Minecraft itself gives an offline player (version 3 UUID of
/// `OfflinePlayer:<name>`), without dashes.
pub fn offline_uuid(name: &str) -> String {
    let mut b: [u8; 16] = Md5::digest(format!("OfflinePlayer:{name}").as_bytes()).into();
    b[6] = (b[6] & 0x0f) | 0x30;
    b[8] = (b[8] & 0x3f) | 0x80;
    hex::encode(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(validate_alt_name("Steve").is_ok());
        assert!(validate_alt_name("a_b_1").is_ok());
        assert!(validate_alt_name("ab").is_err());
        assert!(validate_alt_name("ThisNameIsTooLong").is_err());
        assert!(validate_alt_name("bad name").is_err());
        assert!(validate_alt_name("zażółć").is_err());
    }

    #[test]
    fn uuid_matches_minecraft() {
        // Known value: offline UUID of "Notch" is b50ad385-829d-3141-a216-7e7d7539ba7f.
        assert_eq!(offline_uuid("Notch"), "b50ad385829d3141a2167e7d7539ba7f");
    }
}
