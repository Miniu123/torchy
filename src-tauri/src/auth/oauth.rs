//! Microsoft identity platform, OAuth 2.0 Authorization Code flow with PKCE
//! for a public (desktop) client, as recommended by RFC 8252:
//!
//! 1. The launcher opens the Microsoft sign-in page in the **system browser**.
//!    The password is typed only on Microsoft's page, never in the launcher.
//! 2. Microsoft redirects to `http://localhost:<random port>/callback`, served
//!    by a one-shot listener bound to the loopback interface.
//! 3. The code is exchanged for tokens using the PKCE verifier (no secret).
//!
//! Endpoints: `https://login.microsoftonline.com/consumers/oauth2/v2.0/...`
//! (`consumers` tenant is required for `XboxLive.signin`).

use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use url::Url;

use crate::error::{AppError, AppResult};

pub const AUTHORIZE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize";
pub const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
pub const SCOPE: &str = "XboxLive.signin offline_access";
pub const REDIRECT_PATH: &str = "/callback";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);

pub struct MsTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
}

impl std::fmt::Debug for MsTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MsTokens([UKRYTO])")
    }
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct TokenError {
    error: String,
    #[serde(default)]
    error_description: Option<String>,
}

pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
}

fn random_b64(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    URL_SAFE_NO_PAD.encode(buf)
}

pub fn pkce() -> Pkce {
    // 64 random bytes → 86 chars, within RFC 7636's 43..=128.
    let verifier = random_b64(64);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    Pkce { verifier, challenge }
}

pub fn authorize_url(client_id: &str, redirect_uri: &str, challenge: &str, state: &str) -> String {
    let mut url = Url::parse(AUTHORIZE_URL).expect("static URL");
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_mode", "query")
        .append_pair("scope", SCOPE)
        .append_pair("state", state)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("prompt", "select_account");
    url.into()
}

/// Ready-to-use loopback listener. Bind first, then build the URL.
pub struct Loopback {
    v4: TcpListener,
    v6: Option<TcpListener>,
    pub port: u16,
}

impl Loopback {
    pub async fn bind() -> AppResult<Self> {
        let v4 = TcpListener::bind(("127.0.0.1", 0)).await?;
        let port = v4.local_addr()?.port();
        // Browsers may resolve `localhost` to ::1 first; listen there too if possible.
        let v6 = TcpListener::bind(("::1", port)).await.ok();
        Ok(Loopback { v4, v6, port })
    }

    pub fn redirect_uri(&self) -> String {
        format!("http://localhost:{}{}", self.port, REDIRECT_PATH)
    }

    async fn accept(&self) -> std::io::Result<TcpStream> {
        match &self.v6 {
            Some(v6) => tokio::select! {
                r = self.v4.accept() => r.map(|(s, _)| s),
                r = v6.accept() => r.map(|(s, _)| s),
            },
            None => self.v4.accept().await.map(|(s, _)| s),
        }
    }

    /// Wait for the redirect and return the authorization code.
    pub async fn wait_for_code(&self, expected_state: &str) -> AppResult<String> {
        let fut = async {
            loop {
                let mut stream = self.accept().await?;
                let mut buf = vec![0u8; 8192];
                let n = tokio::time::timeout(Duration::from_secs(10), stream.read(&mut buf))
                    .await
                    .unwrap_or(Ok(0))?;
                let request = String::from_utf8_lossy(&buf[..n]);
                let target = request
                    .lines()
                    .next()
                    .and_then(|l| l.strip_prefix("GET "))
                    .and_then(|l| l.split(' ').next())
                    .unwrap_or("");

                match parse_callback(target, expected_state) {
                    CallbackResult::NotCallback => {
                        let _ = respond(&mut stream, "404 Not Found", "").await;
                    }
                    CallbackResult::Code(code) => {
                        let _ = respond(&mut stream, "200 OK", PAGE_OK).await;
                        return Ok(code);
                    }
                    CallbackResult::Error(msg) => {
                        let _ = respond(&mut stream, "400 Bad Request", PAGE_ERR).await;
                        return Err(AppError::Auth(msg));
                    }
                }
            }
        };
        match tokio::time::timeout(LOGIN_TIMEOUT, fut).await {
            Ok(r) => r,
            Err(_) => Err(AppError::Auth("upłynął limit czasu logowania (5 minut).".into())),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum CallbackResult {
    NotCallback,
    Code(String),
    Error(String),
}

pub fn parse_callback(target: &str, expected_state: &str) -> CallbackResult {
    let Ok(url) = Url::parse(&format!("http://localhost{target}")) else {
        return CallbackResult::NotCallback;
    };
    if url.path() != REDIRECT_PATH {
        return CallbackResult::NotCallback;
    }
    let mut code = None;
    let mut state = None;
    let mut error = None;
    let mut desc = None;
    for (k, v) in url.query_pairs() {
        match k.as_ref() {
            "code" => code = Some(v.into_owned()),
            "state" => state = Some(v.into_owned()),
            "error" => error = Some(v.into_owned()),
            "error_description" => desc = Some(v.into_owned()),
            _ => {}
        }
    }
    if state.as_deref() != Some(expected_state) {
        return CallbackResult::Error("niezgodny parametr state (możliwa próba podszycia się). Spróbuj ponownie.".into());
    }
    if let Some(err) = error {
        let msg = match err.as_str() {
            "access_denied" => "anulowano logowanie lub odmówiono zgody.".to_string(),
            _ => format!("{err}: {}", sanitize(desc.as_deref().unwrap_or(""))),
        };
        return CallbackResult::Error(msg);
    }
    match code {
        Some(c) if !c.is_empty() && c.len() < 4096 => CallbackResult::Code(c),
        _ => CallbackResult::Error("brak kodu autoryzacji w odpowiedzi.".into()),
    }
}

fn sanitize(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(300).collect()
}

const PAGE_OK: &str = "<!doctype html><meta charset=utf-8><title>Torchy</title><body style=\"font-family:sans-serif;background:#0b1620;color:#e8f1ea;display:grid;place-items:center;height:100vh;margin:0\"><main><h1>Zalogowano</h1><p>Możesz zamknąć tę kartę i wrócić do Torchy.</p></main>";
const PAGE_ERR: &str = "<!doctype html><meta charset=utf-8><title>Torchy</title><body style=\"font-family:sans-serif;background:#0b1620;color:#e8f1ea;display:grid;place-items:center;height:100vh;margin:0\"><main><h1>Logowanie nieudane</h1><p>Wróć do Torchy, aby zobaczyć szczegóły.</p></main>";

async fn respond(stream: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(resp.as_bytes()).await?;
    stream.shutdown().await
}

async fn token_request(client: &reqwest::Client, form: &[(&str, &str)]) -> AppResult<MsTokens> {
    let resp = client.post(TOKEN_URL).form(form).send().await?;
    let status = resp.status();
    let body = resp.bytes().await?;
    if status.is_success() {
        let t: TokenResponse = serde_json::from_slice(&body)
            .map_err(|_| AppError::Auth("niepoprawna odpowiedź serwera Microsoft.".into()))?;
        return Ok(MsTokens { access_token: t.access_token, refresh_token: t.refresh_token });
    }
    match serde_json::from_slice::<TokenError>(&body) {
        Ok(e) if e.error == "invalid_grant" => Err(AppError::SessionExpired),
        Ok(e) if e.error == "invalid_client" || e.error == "unauthorized_client" => Err(AppError::NotConfigured(
            "Microsoft odrzucił identyfikator aplikacji (client ID). Sprawdź rejestrację aplikacji w Azure (typ: aplikacja publiczna, konta osobiste Microsoft).".into(),
        )),
        Ok(e) => Err(AppError::Auth(format!(
            "{}: {}",
            e.error,
            sanitize(e.error_description.as_deref().unwrap_or("")).lines().next().unwrap_or("")
        ))),
        Err(_) => Err(AppError::Auth(format!("serwer Microsoft zwrócił błąd {status}."))),
    }
}

pub async fn exchange_code(
    client: &reqwest::Client,
    client_id: &str,
    code: &str,
    redirect_uri: &str,
    verifier: &str,
) -> AppResult<MsTokens> {
    token_request(
        client,
        &[
            ("client_id", client_id),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("code_verifier", verifier),
            ("scope", SCOPE),
        ],
    )
    .await
}

pub async fn refresh(client: &reqwest::Client, client_id: &str, refresh_token: &str) -> AppResult<MsTokens> {
    token_request(
        client,
        &[
            ("client_id", client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("scope", SCOPE),
        ],
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_is_s256_of_verifier() {
        let p = pkce();
        assert!((43..=128).contains(&p.verifier.len()));
        assert_eq!(p.challenge, URL_SAFE_NO_PAD.encode(Sha256::digest(p.verifier.as_bytes())));
        assert_ne!(pkce().verifier, p.verifier);
    }

    #[test]
    fn authorize_url_has_required_params() {
        let u = authorize_url("00000000-0000-0000-0000-000000000000", "http://localhost:1234/callback", "ch", "st");
        let url = Url::parse(&u).unwrap();
        assert_eq!(url.host_str(), Some("login.microsoftonline.com"));
        let q: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(q["code_challenge_method"], "S256");
        assert_eq!(q["scope"], "XboxLive.signin offline_access");
        assert_eq!(q["redirect_uri"], "http://localhost:1234/callback");
        assert!(!u.contains("password"));
    }

    #[test]
    fn callback_parsing() {
        assert_eq!(parse_callback("/favicon.ico", "s"), CallbackResult::NotCallback);
        assert_eq!(parse_callback("/callback?code=abc&state=s", "s"), CallbackResult::Code("abc".into()));
        assert!(matches!(parse_callback("/callback?code=abc&state=other", "s"), CallbackResult::Error(_)));
        assert!(matches!(parse_callback("/callback?code=abc", "s"), CallbackResult::Error(_)));
        assert!(matches!(
            parse_callback("/callback?error=access_denied&state=s", "s"),
            CallbackResult::Error(_)
        ));
    }
}
