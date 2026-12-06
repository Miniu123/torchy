//! Downloading with integrity checks.
//!
//! - URL must be on the official allow-list ([`crate::net::ensure_game_file_url`]).
//! - Data is streamed to a temporary file while hashing; the file is moved
//!   into place only after the SHA-1 (and size, when known) match.
//! - Existing files whose hash already matches are skipped.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::{stream, StreamExt};
use sha1::{Digest, Sha1};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::error::{AppError, AppResult};
use crate::net::ensure_game_file_url;

/// Hard cap for any single file without a declared size.
const MAX_UNDECLARED_SIZE: u64 = 512 * 1024 * 1024;
const RETRIES: u32 = 3;

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub url: String,
    pub path: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub executable: bool,
}

pub async fn sha1_of_file(path: &Path) -> std::io::Result<String> {
    let mut file = tokio::fs::File::open(path).await?;
    let mut hasher = Sha1::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// True if `path` exists and matches the expected hash (or size, when no
/// hash is published).
pub async fn is_up_to_date(path: &Path, sha1: Option<&str>, size: Option<u64>) -> bool {
    let Ok(meta) = tokio::fs::metadata(path).await else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    if let Some(size) = size {
        if meta.len() != size {
            return false;
        }
    }
    match sha1 {
        Some(expected) => sha1_of_file(path)
            .await
            .map(|h| h.eq_ignore_ascii_case(expected))
            .unwrap_or(false),
        None => true,
    }
}

fn display_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// A temporary download file that deletes itself unless it was moved into
/// place. Also covers downloads stopped half-way (the future is dropped when
/// the user cancels), where no error path runs.
struct TempFile {
    path: PathBuf,
    keep: bool,
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

async fn download_attempt(client: &reqwest::Client, task: &DownloadTask, on_bytes: &(dyn Fn(u64) + Send + Sync)) -> AppResult<u64> {
    let url = ensure_game_file_url(&task.url)?;
    let parent = task.path.parent().ok_or_else(|| AppError::Internal("ścieżka bez katalogu".into()))?;
    tokio::fs::create_dir_all(parent).await?;

    let resp = client.get(url).send().await?.error_for_status()?;
    let limit = task.size.unwrap_or(MAX_UNDECLARED_SIZE);
    if let Some(len) = resp.content_length() {
        if len > limit {
            return Err(AppError::Checksum(display_name(&task.path)));
        }
    }

    let mut guard = TempFile { path: task.path.with_extension(format!("part-{}", rand::random::<u32>())), keep: false };
    let tmp = guard.path.clone();
    let result: AppResult<u64> = async {
        let mut file = tokio::fs::File::create(&tmp).await?;
        let mut hasher = Sha1::new();
        let mut written: u64 = 0;
        let mut body = resp.bytes_stream();
        while let Some(chunk) = body.next().await {
            let chunk = chunk?;
            written += chunk.len() as u64;
            if written > limit {
                return Err(AppError::Checksum(display_name(&task.path)));
            }
            hasher.update(&chunk);
            file.write_all(&chunk).await?;
            on_bytes(chunk.len() as u64);
        }
        file.flush().await?;
        file.sync_all().await?;
        drop(file);

        if let Some(size) = task.size {
            if written != size {
                return Err(AppError::Checksum(display_name(&task.path)));
            }
        }
        if let Some(expected) = &task.sha1 {
            let actual = hex::encode(hasher.finalize());
            if !actual.eq_ignore_ascii_case(expected) {
                return Err(AppError::Checksum(display_name(&task.path)));
            }
        }
        #[cfg(unix)]
        if task.executable {
            use std::os::unix::fs::PermissionsExt;
            tokio::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)).await?;
        }
        tokio::fs::rename(&tmp, &task.path).await?;
        Ok(written)
    }
    .await;

    // After a successful rename nothing is left at `tmp`.
    guard.keep = result.is_ok();
    result
}

/// Download one file (with retries) unless it is already up to date.
/// Returns the number of bytes downloaded (0 when skipped).
pub async fn download_one(client: &reqwest::Client, task: &DownloadTask, on_bytes: &(dyn Fn(u64) + Send + Sync)) -> AppResult<u64> {
    if is_up_to_date(&task.path, task.sha1.as_deref(), task.size).await {
        return Ok(0);
    }
    let mut last_err = None;
    for attempt in 0..RETRIES {
        match download_attempt(client, task, on_bytes).await {
            Ok(n) => return Ok(n),
            Err(e @ AppError::Validation(_)) => return Err(e),
            Err(e) => {
                last_err = Some(e);
                tokio::time::sleep(Duration::from_millis(400 * (attempt as u64 + 1))).await;
            }
        }
    }
    Err(last_err.unwrap_or_else(|| AppError::Internal("nieznany błąd pobierania".into())))
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BatchProgress {
    pub files_done: u64,
    pub files_total: u64,
    pub bytes_done: u64,
    pub bytes_total: u64,
}

/// Download many files concurrently. `progress` is called after each file
/// and periodically while bytes arrive; callers throttle UI updates.
pub async fn download_all(
    client: &reqwest::Client,
    tasks: Vec<DownloadTask>,
    concurrency: usize,
    progress: Arc<dyn Fn(BatchProgress) + Send + Sync>,
) -> AppResult<()> {
    let files_total = tasks.len() as u64;
    let bytes_total: u64 = tasks.iter().filter_map(|t| t.size).sum();
    let files_done = Arc::new(AtomicU64::new(0));
    let bytes_done = Arc::new(AtomicU64::new(0));

    let snapshot = {
        let files_done = files_done.clone();
        let bytes_done = bytes_done.clone();
        move || BatchProgress {
            files_done: files_done.load(Ordering::Relaxed),
            files_total,
            bytes_done: bytes_done.load(Ordering::Relaxed),
            bytes_total,
        }
    };
    progress(snapshot());

    let results = stream::iter(tasks)
        .map(|task| {
            let client = client.clone();
            let files_done = files_done.clone();
            let bytes_done = bytes_done.clone();
            let progress = progress.clone();
            let snapshot = snapshot.clone();
            async move {
                let on_bytes = {
                    let bytes_done = bytes_done.clone();
                    let progress = progress.clone();
                    let snapshot = snapshot.clone();
                    move |n: u64| {
                        bytes_done.fetch_add(n, Ordering::Relaxed);
                        progress(snapshot());
                    }
                };
                let res = download_one(&client, &task, &on_bytes).await;
                if res.as_ref().map(|n| *n == 0).unwrap_or(false) {
                    // Skipped (already present): count its declared size as done.
                    if let Some(size) = task.size {
                        bytes_done.fetch_add(size, Ordering::Relaxed);
                    }
                }
                files_done.fetch_add(1, Ordering::Relaxed);
                progress(snapshot());
                res
            }
        })
        .buffer_unordered(concurrency.max(1))
        .collect::<Vec<_>>()
        .await;

    for r in results {
        r?;
    }
    Ok(())
}

/// Download (if needed) and read a small JSON file with optional hash check.
pub async fn fetch_json_cached<T: serde::de::DeserializeOwned>(
    client: &reqwest::Client,
    url: &str,
    path: &Path,
    sha1: Option<&str>,
    size: Option<u64>,
) -> AppResult<T> {
    let task = DownloadTask {
        url: url.to_string(),
        path: path.to_path_buf(),
        sha1: sha1.map(str::to_string),
        size,
        executable: false,
    };
    download_one(client, &task, &|_| {}).await?;
    let bytes = tokio::fs::read(path).await?;
    Ok(serde_json::from_slice(&bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn up_to_date_checks_hash_and_size() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("f.txt");
        tokio::fs::write(&p, b"hello").await.unwrap();
        let h = "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d"; // sha1("hello")
        assert!(is_up_to_date(&p, Some(h), Some(5)).await);
        assert!(!is_up_to_date(&p, Some(h), Some(6)).await);
        assert!(!is_up_to_date(&p, Some("0000000000000000000000000000000000000000"), None).await);
        assert!(!is_up_to_date(&dir.path().join("missing"), None, None).await);
    }

    #[tokio::test]
    async fn rejects_unofficial_host_before_network() {
        let client = reqwest::Client::new();
        let dir = tempfile::tempdir().unwrap();
        let task = DownloadTask {
            url: "https://example.com/evil.jar".into(),
            path: dir.path().join("evil.jar"),
            sha1: None,
            size: None,
            executable: false,
        };
        let err = download_one(&client, &task, &|_| {}).await.unwrap_err();
        assert_eq!(err.kind(), "validation");
        assert!(!task.path.exists());
    }

    #[test]
    fn temp_file_removed_unless_kept() {
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("a.part-1");
        let kept = dir.path().join("b.part-2");
        std::fs::write(&gone, b"half").unwrap();
        std::fs::write(&kept, b"done").unwrap();
        drop(TempFile { path: gone.clone(), keep: false });
        drop(TempFile { path: kept.clone(), keep: true });
        assert!(!gone.exists());
        assert!(kept.exists());
    }
}
