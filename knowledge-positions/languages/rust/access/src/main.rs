use jitk_access as access;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn dropbox_credentials() -> access::Result<PathBuf> {
    if let Some(home) = std::env::var_os("JITK_HOME") {
        return Ok(PathBuf::from(home).join("dropbox-read.json"));
    }
    Ok(
        PathBuf::from(std::env::var_os("HOME").ok_or("owner_home_unavailable")?)
            .join("jitk/jit-ladybug/dropbox-read.json"),
    )
}
fn provider_path(locator: &str) -> access::Result<(opendal::Operator, String)> {
    for (prefix, provider) in [("dropbox:///", "dropbox"), ("gdrive:///", "gdrive")] {
        if let Some(path) = locator.strip_prefix(prefix) {
            if path
                .split('/')
                .any(|part| part == ".." || part == "." || part.contains('\\'))
            {
                return Err("invalid_source_path".into());
            }
            let op = if provider == "dropbox" {
                access::dropbox("/", &dropbox_credentials()?)?
            } else {
                access::gdrive("/")?
            };
            return Ok((
                op,
                if path.is_empty() {
                    "/".into()
                } else {
                    path.into()
                },
            ));
        }
    }
    if let Some(path) = locator.strip_prefix("file://") {
        let p = Path::new(path);
        if !p.is_absolute() {
            return Err("absolute_file_path_required".into());
        }
        if p.is_dir() {
            return Ok((access::local(path)?, "/".into()));
        }
        let parent = p
            .parent()
            .and_then(Path::to_str)
            .ok_or("invalid_file_path")?;
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("invalid_file_path")?;
        return Ok((access::local(parent)?, name.into()));
    }
    Err("unsupported_source_locator".into())
}
async fn execute(action: &str, locator: &str) -> access::Result<Value> {
    const CAP: usize = 64 * 1024 * 1024;
    match action {
        "list" => {
            if let Some((owner, repo)) = access::github_repository(locator) {
                let (files, omitted, revision) = access::github_snapshot(owner, repo, false)?;
                return Ok(json!({"revision":revision,"files":files,"omitted":omitted}));
            }
            let (op, path) = provider_path(locator)?;
            let path = if path.ends_with('/') {
                path
            } else {
                format!("{path}/")
            };
            Ok(json!({"entries":access::list(&op,&path).await?}))
        }
        "read" => {
            let bytes = if access::pinned_github(locator) {
                access::read_pinned_github(locator, CAP, false)?
            } else {
                let (op, path) = provider_path(locator)?;
                access::read(&op, &path, CAP).await?
            };
            Ok(access::report_bytes(&bytes))
        }
        _ => Err("expected list or read".into()),
    }
}
#[tokio::main]
async fn main() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into()),
        )
        .with_writer(std::io::stderr)
        .try_init();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 || !["list", "read"].contains(&args[0].as_str()) {
        eprintln!("usage: jitk-access list|read <source-locator>");
        std::process::exit(2);
    }
    match execute(&args[0], &args[1]).await {
        Ok(r) => println!("{}", r),
        Err(reason) => {
            eprintln!("{}", json!({"status":"failed","reason":reason}));
            std::process::exit(1);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_github_locators() {
        assert_eq!(
            access::github_repository("https://github.com/owner/repo.git/"),
            Some(("owner", "repo"))
        );
        assert!(access::github_repository("https://github.com.evil/owner/repo").is_none());
        let base="https://raw.githubusercontent.com/owner/repo/0123456789abcdef0123456789abcdef01234567/";
        assert!(access::pinned_github(&format!("{base}a/b%20c.txt")));
        for bad in ["../a", "%2E%2E/a", "%2F", "a?query", "a%00"] {
            assert!(!access::pinned_github(&format!("{base}{bad}")));
        }
    }
    #[tokio::test]
    async fn local_recursive_and_exact_read() {
        let root = std::env::temp_dir().join(format!(
            "jitk-access-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("a/b")).unwrap();
        std::fs::write(root.join("a/b/file"), b"abc").unwrap();
        std::fs::write(root.join("empty"), b"").unwrap();
        let op = access::local(root.to_str().unwrap()).unwrap();
        let paths = access::list(&op, "/").await.unwrap();
        assert!(paths.iter().any(|e| e["path"] == "a/b/file"));
        assert_eq!(access::read(&op, "a/b/file", 3).await.unwrap(), b"abc");
        assert_eq!(access::read(&op, "empty", 3).await.unwrap(), b"");
        assert!(access::read(&op, "a/b/file", 2).await.is_err());
        assert!(access::read(&op, "missing", 3).await.is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
