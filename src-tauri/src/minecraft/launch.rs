//! Starting the game process and streaming its output to the launch log.

use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};

use super::args::redact_str;
use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogLine {
    /// `launcher`, `stdout` or `stderr`.
    pub stream: &'static str,
    pub line: String,
}

pub type LogSink = Arc<dyn Fn(LogLine) + Send + Sync>;

/// Environment variables that make the JVM load extra agents/options
/// regardless of the command line. They are removed for the game process.
const SCRUBBED_ENV: &[&str] = &["JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVA_OPTIONS", "CLASSPATH"];

fn pump<R: AsyncRead + Unpin + Send + 'static>(reader: R, stream: &'static str, secret: Arc<String>, log: LogSink) {
    tokio::spawn(async move {
        let mut reader = BufReader::new(reader);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let text = String::from_utf8_lossy(&buf);
                    let text = text.trim_end_matches(['\r', '\n']);
                    log(LogLine { stream, line: redact_str(text, &secret) });
                }
            }
        }
    });
}

/// Spawn the game. Returns the PID; `on_exit` runs with the exit code.
pub fn spawn_game(
    java: &Path,
    args: &[String],
    cwd: &Path,
    secret: String,
    log: LogSink,
    kill: tokio::sync::oneshot::Receiver<()>,
    on_exit: impl FnOnce(Option<i32>) + Send + 'static,
) -> AppResult<u32> {
    let mut cmd = tokio::process::Command::new(java);
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(false);
    for var in SCRUBBED_ENV {
        cmd.env_remove(var);
    }
    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Launch(format!("Nie udało się uruchomić Javy ({}): {e}", java.display())))?;
    let pid = child.id().unwrap_or_default();
    let secret = Arc::new(secret);
    if let Some(out) = child.stdout.take() {
        pump(out, "stdout", secret.clone(), log.clone());
    }
    if let Some(err) = child.stderr.take() {
        pump(err, "stderr", secret.clone(), log.clone());
    }
    tokio::spawn(async move {
        // `Ok(())` only when the user asked to stop the game; a dropped
        // sender disables that branch.
        let finished = tokio::select! {
            s = child.wait() => Some(s),
            Ok(()) = kill => None,
        };
        let status = match finished {
            Some(s) => s,
            None => {
                let _ = child.start_kill();
                child.wait().await
            }
        };
        on_exit(status.ok().and_then(|s| s.code()));
    });
    Ok(pid)
}
