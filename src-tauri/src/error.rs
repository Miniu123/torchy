//! Single error type for the whole app. It serializes to `{ kind, message }`
//! so the UI can show a readable message and react to specific kinds.
//!
//! Messages must never contain tokens or other secrets.

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    Validation(String),

    #[error("Brak akceptacji EULA Minecrafta. Zaakceptuj EULA, aby pobrać lub uruchomić grę.")]
    EulaNotAccepted,

    #[error("{0}")]
    NotConfigured(String),

    #[error("Nie jesteś zalogowany kontem Microsoft.")]
    NotSignedIn,

    #[error("Sesja wygasła. Zaloguj się ponownie.")]
    SessionExpired,

    #[error("To konto nie ma dostępu do Minecraft: Java Edition. Gra nie zostanie uruchomiona.")]
    NoOwnership,

    #[error("Logowanie nie powiodło się: {0}")]
    Auth(String),

    #[error("Błąd sieci: {0}")]
    Network(String),

    #[error("Niezgodna suma kontrolna pliku {0}. Plik został odrzucony.")]
    Checksum(String),

    #[error("Błąd systemu plików: {0}")]
    Io(String),

    #[error("Magazyn sekretów systemu jest niedostępny: {0}")]
    Keyring(String),

    #[error("{0}")]
    Busy(String),

    #[error("Anulowano pobieranie plików gry.")]
    Cancelled,

    #[error("{0}")]
    Launch(String),

    #[error("Błąd wewnętrzny: {0}")]
    Internal(String),
}

impl AppError {
    pub fn kind(&self) -> &'static str {
        match self {
            AppError::Validation(_) => "validation",
            AppError::EulaNotAccepted => "eula",
            AppError::NotConfigured(_) => "not_configured",
            AppError::NotSignedIn => "not_signed_in",
            AppError::SessionExpired => "session_expired",
            AppError::NoOwnership => "no_ownership",
            AppError::Auth(_) => "auth",
            AppError::Network(_) => "network",
            AppError::Checksum(_) => "checksum",
            AppError::Io(_) => "io",
            AppError::Keyring(_) => "keyring",
            AppError::Busy(_) => "busy",
            AppError::Cancelled => "cancelled",
            AppError::Launch(_) => "launch",
            AppError::Internal(_) => "internal",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = serializer.serialize_struct("AppError", 2)?;
        s.serialize_field("kind", self.kind())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Internal(format!("niepoprawny JSON: {e}"))
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        // reqwest errors may include the URL; our URLs never carry secrets
        // (tokens go in headers/bodies), so the URL without query is safe.
        let e = e.without_url();
        AppError::Network(e.to_string())
    }
}

impl From<keyring::Error> for AppError {
    fn from(e: keyring::Error) -> Self {
        AppError::Keyring(e.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
