use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessError {
    LoginRequired,
    AccessDenied,
    RateLimited,
    NotFound,
    MissingExecutable,
    ReadFailed,
    Timeout,
    TooLarge,
    InvalidCapability,
}
impl AccessError {
    pub fn reason(self) -> &'static str {
        match self {
            Self::LoginRequired => "github_cli_login_required",
            Self::AccessDenied => "github_access_denied",
            Self::RateLimited => "github_rate_limited",
            Self::NotFound => "github_not_found",
            Self::MissingExecutable => "source_reader_missing",
            Self::ReadFailed => "source_reader_failed",
            Self::Timeout => "source_reader_timeout",
            Self::TooLarge => "source_too_large",
            Self::InvalidCapability => "source_reader_invalid",
        }
    }
}

fn executable(program: &str) -> PathBuf {
    if Path::new(program).components().count() != 1 {
        return PathBuf::from(program);
    }
    // launchd often has a minimal PATH. Discover installed user tools without
    // requiring new credentials or inheriting arbitrary shell startup scripts.
    let paths = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .chain([
            PathBuf::from("/opt/homebrew/bin"),
            PathBuf::from("/usr/local/bin"),
        ])
        .chain(std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/bin")));
    use std::os::unix::fs::PermissionsExt;
    paths
        .filter(|p| p.is_absolute())
        .map(|p| p.join(program))
        .find(|p| {
            p.metadata()
                .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
        })
        .unwrap_or_else(|| PathBuf::from(program))
}

pub fn read_command(
    argv: &[String],
    cap: usize,
    timeout: Duration,
) -> Result<Vec<u8>, AccessError> {
    if cap == 0 || cap > 64 * 1024 * 1024 || argv.is_empty() {
        return Err(AccessError::InvalidCapability);
    }
    let mut child = Command::new(executable(&argv[0]))
        .args(&argv[1..])
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .env("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => AccessError::MissingExecutable,
            _ => AccessError::ReadFailed,
        })?;
    let stderr = child.stderr.take().ok_or(AccessError::ReadFailed)?;
    let (err_tx, err_rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        // Keep only a bounded diagnostic prefix; discard the remainder. Never log raw stderr.
        let mut stderr = stderr;
        let mut raw = Vec::new();
        let _ = stderr.by_ref().take(16384).read_to_end(&mut raw);
        let _ = io::copy(&mut stderr, &mut io::sink());
        let _ = err_tx.send(raw);
    });
    let stdout = child.stdout.take().ok_or(AccessError::ReadFailed)?;
    let (tx, rx) = mpsc::sync_channel(1);
    thread::spawn(move || {
        let mut raw = Vec::new();
        let result = stdout
            .take(cap as u64 + 1)
            .read_to_end(&mut raw)
            .map(|_| raw);
        let _ = tx.send(result);
    });
    let deadline = Instant::now() + timeout;
    let result = match rx.recv_timeout(timeout) {
        Ok(Ok(raw)) if raw.len() > cap => Err(AccessError::TooLarge),
        Ok(Ok(raw)) => loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    break if status.success() {
                        Ok(raw)
                    } else {
                        let raw = err_rx
                            .recv_timeout(Duration::from_millis(250))
                            .unwrap_or_default();
                        let msg = String::from_utf8_lossy(&raw).to_ascii_lowercase();
                        Err(if msg.contains("rate limit") {
                            AccessError::RateLimited
                        } else if msg.contains("gh auth login") || msg.contains("gh_token") {
                            AccessError::LoginRequired
                        } else if msg.contains("http 401") || msg.contains("http 403") {
                            AccessError::AccessDenied
                        } else if msg.contains("http 404") {
                            AccessError::NotFound
                        } else {
                            AccessError::ReadFailed
                        })
                    }
                }
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                Ok(None) => break Err(AccessError::Timeout),
                Err(_) => break Err(AccessError::ReadFailed),
            }
        },
        Ok(Err(_)) => Err(AccessError::ReadFailed),
        Err(_) => Err(AccessError::Timeout),
    };
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}
