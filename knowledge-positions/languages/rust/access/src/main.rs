use jitk_access as access;
use serde_json::{json, Value};

async fn execute(action: &str, locator: &str) -> access::Result<Value> {
    const CAP: usize = 64 * 1024 * 1024;
    match action {
        "list" => access::list_source(locator, false).await,
        "read" => Ok(access::report_bytes(&access::read_source(locator, CAP, false).await?)),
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
