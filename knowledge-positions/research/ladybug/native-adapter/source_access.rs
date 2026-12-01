//! Source access before the existing parser. A successful read is the check.
//! Commands come only from the trusted owner configuration or the exact
//! commit-addressed GitHub capability; never from MCP arguments or a shell.
use std::{io::{self, Read}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::mpsc, thread, time::{Duration, Instant}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessError { NoCapability, MissingExecutable, ReadFailed, Timeout, TooLarge, InvalidCapability }
impl AccessError {
    pub fn reason(self) -> &'static str { match self {
        Self::NoCapability => "source_reader_unconfigured",
        Self::MissingExecutable => "source_reader_missing",
        Self::ReadFailed => "source_reader_failed",
        Self::Timeout => "source_reader_timeout",
        Self::TooLarge => "source_too_large",
        Self::InvalidCapability => "source_reader_invalid",
    } }
    pub fn action(self) -> &'static str { match self {
        Self::NoCapability => "Connect an approved read-only source capability in the owner context.",
        Self::MissingExecutable => "Install or expose the configured source CLI to the owner process.",
        Self::ReadFailed => "Check the existing CLI login and source permission in the owner context; retry the same source.",
        Self::Timeout => "Check source availability and retry the exact read.",
        Self::TooLarge => "Use the operator-approved source byte limit.",
        Self::InvalidCapability => "Correct the operator's source-reader configuration or use an exact source locator.",
    } }
}

/// A raw GitHub commit locator has an unambiguous API equivalent. Do not guess
/// branch/path boundaries or accept redirects, credential-bearing URLs, or a
/// different repository. Other providers use the same argv capability seam.
pub fn github_reader(url: &str) -> Result<Vec<String>, AccessError> {
    let rest = url.strip_prefix("https://raw.githubusercontent.com/").ok_or(AccessError::NoCapability)?;
    let mut parts = rest.splitn(4, '/');
    let (owner, repo, rev, file) = (parts.next(), parts.next(), parts.next(), parts.next());
    let (owner, repo, rev, file) = match (owner,repo,rev,file) {
        (Some(o),Some(r),Some(v),Some(f)) => (o,r,v,f), _ => return Err(AccessError::InvalidCapability)
    };
    let safe = |v: &str| !v.is_empty() && v != "." && v != ".." && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    if !safe(owner) || !safe(repo) || rev.len()!=40 || !rev.bytes().all(|b| b.is_ascii_hexdigit()) || !file.split('/').all(safe) {
        return Err(AccessError::InvalidCapability);
    }
    Ok(vec!["gh".into(), "api".into(), "--method".into(), "GET".into(), "--hostname".into(), "github.com".into(), "-H".into(), "Accept: application/vnd.github+json".into(), format!("repos/{owner}/{repo}/contents/{file}?ref={rev}")])
}

pub fn configured_reader(template: &[String], url: &str) -> Result<Vec<String>, AccessError> {
    if template.is_empty() || template.len()>32 || template[0].is_empty() || template[0].contains("{url}") ||
        !template[1..].iter().any(|arg| arg=="{url}") || template.iter().any(|a| a.contains('\0') || a.len()>8192 || (a.contains("{url}") && a!="{url}")) {
        return Err(AccessError::InvalidCapability);
    }
    Ok(template.iter().map(|arg| arg.replace("{url}",url)).collect())
}

fn executable(program: &str) -> PathBuf {
    if Path::new(program).components().count()!=1 { return PathBuf::from(program); }
    // launchd often has a minimal PATH. Discover installed user tools without
    // requiring new credentials or inheriting arbitrary shell startup scripts.
    let paths=std::env::var_os("PATH").into_iter().flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).chain(
        [PathBuf::from("/opt/homebrew/bin"),PathBuf::from("/usr/local/bin")]).chain(
        std::env::var_os("HOME").map(|p|PathBuf::from(p).join(".local/bin")));
    use std::os::unix::fs::PermissionsExt;
    paths.filter(|p|p.is_absolute()).map(|p|p.join(program)).find(|p|p.metadata().map(|m|m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)).unwrap_or_else(||PathBuf::from(program))
}

pub fn read_command(argv: &[String], cap: usize, timeout: Duration) -> Result<Vec<u8>, AccessError> {
    if cap==0 || cap>64*1024*1024 || argv.is_empty() { return Err(AccessError::InvalidCapability); }
    let mut child=Command::new(executable(&argv[0])).args(&argv[1..])
        .env("GH_PROMPT_DISABLED","1").env("GH_NO_UPDATE_NOTIFIER","1")
        .env("GH_NO_EXTENSION_UPDATE_NOTIFIER","1").env("GIT_TERMINAL_PROMPT","0")
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e|match e.kind(){io::ErrorKind::NotFound=>AccessError::MissingExecutable,_=>AccessError::ReadFailed})?;
    let stdout=child.stdout.take().ok_or(AccessError::ReadFailed)?;
    let (tx,rx)=mpsc::sync_channel(1);
    thread::spawn(move || { let mut raw=Vec::new(); let result=stdout.take(cap as u64+1).read_to_end(&mut raw).map(|_|raw); let _=tx.send(result); });
    let deadline=Instant::now()+timeout;
    let result=match rx.recv_timeout(timeout) {
        Ok(Ok(raw)) if raw.len()>cap => Err(AccessError::TooLarge),
        Ok(Ok(raw)) => loop {
            match child.try_wait() {
                Ok(Some(status)) => break if status.success(){Ok(raw)}else{Err(AccessError::ReadFailed)},
                Ok(None) if Instant::now()<deadline => thread::sleep(Duration::from_millis(10)),
                Ok(None) => break Err(AccessError::Timeout),
                Err(_) => break Err(AccessError::ReadFailed),
            }
        },
        Ok(Err(_)) => Err(AccessError::ReadFailed),
        Err(_) => Err(AccessError::Timeout),
    };
    if result.is_err(){let _=child.kill();let _=child.wait();}
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn exact_commit_and_argv() {
        let url="https://raw.githubusercontent.com/org/repo/0123456789012345678901234567890123456789/a/b.md";
        let command=github_reader(url).unwrap();
        assert_eq!(command.last().unwrap(),"repos/org/repo/contents/a/b.md?ref=0123456789012345678901234567890123456789");
        for bad in ["https://raw.githubusercontent.com/org/repo/main/a.md", "https://raw.githubusercontent.com/org/repo/0123456789012345678901234567890123456789/../a", "https://raw.githubusercontent.com/org/repo/0123456789012345678901234567890123456789/a?token=x"] { assert!(github_reader(bad).is_err()); }
        assert_eq!(configured_reader(&["printf".into(),"%s".into(),"{url}".into()],url).unwrap()[2],url);
        assert!(configured_reader(&["{url}".into()],url).is_err());
        assert!(configured_reader(&["printf".into(),"prefix{url}".into()],url).is_err());
    }
    #[test] fn real_process_reads_and_failures() {
        let run=|args: &[&str],cap,ms|read_command(&args.iter().map(|s|s.to_string()).collect::<Vec<_>>(),cap,Duration::from_millis(ms));
        assert_eq!(run(&["printf","%s","exact original bytes"],64,1000).unwrap(),b"exact original bytes");
        assert_eq!(run(&["printf","%s","oversized"],2,1000),Err(AccessError::TooLarge));
        assert_eq!(run(&["false"],10,1000),Err(AccessError::ReadFailed));
        assert_eq!(run(&["jitk-nonexistent-source-reader-8e39"],10,1000),Err(AccessError::MissingExecutable));
        assert_eq!(run(&["sleep","2"],10,20),Err(AccessError::Timeout));
    }
}
