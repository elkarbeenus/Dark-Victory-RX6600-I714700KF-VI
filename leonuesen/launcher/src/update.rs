//! Updates from this repository's releases (`larp-v…` pre-releases), through `curl`.
//! Install: download beside the running AppImage, check SHA-256, keep the old one as `.old`, swap.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub const ASSET: &str = "Leonuesen-larp-x86_64.AppImage";

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub published: String,
    pub body: String,
    pub url: String,
    pub appimage_url: Option<String>,
    pub appimage_size: u64,
    pub sha_url: Option<String>,
}

fn curl() -> Command {
    let mut c = Command::new("curl");
    c.args(["-fsSL", "--connect-timeout", "15", "-H", "User-Agent: leonuesen-launcher"]);
    c
}

/// Releases of `line` (tags `<line>-v…`), newest first.
pub fn parse_releases(json: &str, line: &str) -> Result<Vec<Release>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("Antwort nicht lesbar: {e}"))?;
    let arr = v.as_array().ok_or_else(|| v.get("message").and_then(|m| m.as_str()).unwrap_or("keine Liste").to_string())?;
    let prefix = format!("{line}-v");
    let mut out: Vec<Release> = arr
        .iter()
        .filter(|r| !r["draft"].as_bool().unwrap_or(false))
        .filter_map(|r| {
            let tag = r["tag_name"].as_str()?.to_string();
            if !tag.starts_with(&prefix) {
                return None;
            }
            let assets = r["assets"].as_array().cloned().unwrap_or_default();
            let find = |n: &str| assets.iter().find(|a| a["name"].as_str() == Some(n));
            let app = find(ASSET);
            Some(Release {
                name: r["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(&tag).to_string(),
                tag,
                published: r["published_at"].as_str().unwrap_or("").to_string(),
                body: r["body"].as_str().unwrap_or("").replace("\r\n", "\n"),
                url: r["html_url"].as_str().unwrap_or("").to_string(),
                appimage_url: app.and_then(|a| a["browser_download_url"].as_str()).map(str::to_string),
                appimage_size: app.and_then(|a| a["size"].as_u64()).unwrap_or(0),
                sha_url: find(&format!("{ASSET}.sha256")).and_then(|a| a["browser_download_url"].as_str()).map(str::to_string),
            })
        })
        .collect();
    out.sort_by(|a, b| b.published.cmp(&a.published));
    Ok(out)
}

pub fn fetch(repo: &str, line: &str) -> Result<Vec<Release>, String> {
    let out = curl()
        .args(["-H", "Accept: application/vnd.github+json"])
        .arg(format!("https://api.github.com/repos/{repo}/releases?per_page=100"))
        .output()
        .map_err(|e| format!("curl fehlt: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "keine Verbindung zu GitHub".into() } else { err });
    }
    parse_releases(&String::from_utf8_lossy(&out.stdout), line)
}

/// The releases newer than `installed` (all, newest first, when it is not in the list).
pub fn newer<'a>(releases: &'a [Release], installed: &str) -> Vec<&'a Release> {
    match releases.iter().position(|r| r.tag == installed) {
        Some(i) => releases[..i].iter().collect(),
        // a local build or an unknown version: offer the newest
        None => releases.iter().take(1).collect(),
    }
}

pub fn sha256_of(p: &Path) -> Result<String, String> {
    let out = Command::new("sha256sum").arg(p).output().map_err(|e| e.to_string())?;
    String::from_utf8_lossy(&out.stdout).split_whitespace().next().map(str::to_string).filter(|s| s.len() == 64).ok_or_else(|| "sha256sum ohne Ergebnis".into())
}

/// Downloads `rel` beside `target` and swaps it in (the old one stays as `<target>.old`).
/// `done` counts the bytes written so far.
pub fn install(rel: &Release, target: &Path, done: Arc<AtomicU64>) -> Result<PathBuf, String> {
    let url = rel.appimage_url.as_deref().ok_or("diese Version hat kein AppImage")?;
    let dir = target.parent().ok_or("kein Ordner")?;
    let part = dir.join(format!(".{ASSET}.download"));
    let _ = fs::remove_file(&part);
    let mut child = curl()
        .arg("-o")
        .arg(&part)
        .arg(url)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl fehlt: {e}"))?;
    loop {
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            if !st.success() {
                let mut err = String::new();
                if let Some(mut e) = child.stderr.take() {
                    let _ = e.read_to_string(&mut err);
                }
                let _ = fs::remove_file(&part);
                return Err(format!("Download fehlgeschlagen: {}", err.trim()));
            }
            break;
        }
        done.store(fs::metadata(&part).map(|m| m.len()).unwrap_or(0), Ordering::Relaxed);
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    done.store(fs::metadata(&part).map(|m| m.len()).unwrap_or(0), Ordering::Relaxed);
    if let Some(sha_url) = &rel.sha_url {
        let out = curl().arg(sha_url).output().map_err(|e| e.to_string())?;
        let want = String::from_utf8_lossy(&out.stdout).split_whitespace().next().unwrap_or("").to_lowercase();
        let got = sha256_of(&part)?;
        if want.len() != 64 || want != got {
            let _ = fs::remove_file(&part);
            return Err("Prüfsumme stimmt nicht, Download verworfen".into());
        }
    }
    use std::os::unix::fs::PermissionsExt;
    // exFAT and other drives without Unix modes refuse chmod; their files are executable by mount option
    let _ = fs::set_permissions(&part, fs::Permissions::from_mode(0o755));
    if fs::metadata(&part).map(|m| m.permissions().mode() & 0o111 == 0).unwrap_or(true) {
        let _ = fs::remove_file(&part);
        return Err("das Laufwerk erlaubt kein ausführbares AppImage".into());
    }
    let old = PathBuf::from(format!("{}.old", target.display()));
    if target.exists() {
        fs::rename(target, &old).map_err(|e| format!("altes AppImage nicht umbenennbar: {e}"))?;
    }
    if let Err(e) = fs::rename(&part, target) {
        let _ = fs::rename(&old, target);
        return Err(format!("neues AppImage nicht einsetzbar: {e}"));
    }
    Ok(target.to_path_buf())
}

/// A GitHub time ("2026-12-11T05:40:12Z") in the PC's local time ("11.12.2026 06:40" in
/// Germany in winter), read with `date`; where that fails, as given with "UTC" after it.
pub fn short_date(iso: &str) -> String {
    local_date(iso).unwrap_or_else(|| format!("{} UTC", utc_date(iso)))
}

fn local_date(iso: &str) -> Option<String> {
    let out = std::process::Command::new("date").args(["-d", iso, "+%d.%m.%Y %H:%M"]).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let text = text.trim();
    (out.status.success() && !text.is_empty()).then(|| text.to_string())
}

/// "2026-12-11T05:40:12Z" → "11.12.2026 05:40" (UTC as given).
fn utc_date(iso: &str) -> String {
    let (d, t) = iso.split_once('T').unwrap_or((iso, ""));
    let p: Vec<&str> = d.split('-').collect();
    if p.len() == 3 {
        format!("{}.{}.{} {}", p[2], p[1], p[0], t.get(..5).unwrap_or(""))
    } else {
        iso.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = r#"[
      {"tag_name":"xmem-v0.1.1-test.30","name":"x","draft":false,"published_at":"2026-12-12T08:00:00Z","assets":[]},
      {"tag_name":"larp-v1.3.1-rc.4-test.12","name":"","draft":false,"published_at":"2026-12-11T09:00:00Z","body":"neu\r\nzeile","html_url":"h",
       "assets":[{"name":"Leonuesen-larp-x86_64.AppImage","size":123,"browser_download_url":"https://e/a"},
                 {"name":"Leonuesen-larp-x86_64.AppImage.sha256","size":1,"browser_download_url":"https://e/s"}]},
      {"tag_name":"larp-v1.3.1-rc.5-test.13","draft":true,"published_at":"2026-12-13T09:00:00Z","assets":[]},
      {"tag_name":"larp-v1.3.1-rc.4-test.11","name":"t11","draft":false,"published_at":"2026-12-11T05:40:00Z","assets":[]},
      {"tag_name":"larp-v1.3.1-rc.3-test.10","name":"t10","draft":false,"published_at":"2026-12-10T08:50:00Z","assets":[]}
    ]"#;

    #[test]
    fn only_this_line_newest_first_no_drafts() {
        let r = parse_releases(JSON, "larp").unwrap();
        let tags: Vec<&str> = r.iter().map(|r| r.tag.as_str()).collect();
        assert_eq!(tags, ["larp-v1.3.1-rc.4-test.12", "larp-v1.3.1-rc.4-test.11", "larp-v1.3.1-rc.3-test.10"]);
        assert_eq!(r[0].name, "larp-v1.3.1-rc.4-test.12");
        assert_eq!(r[0].body, "neu\nzeile");
        assert_eq!(r[0].appimage_size, 123);
        assert_eq!(r[0].sha_url.as_deref(), Some("https://e/s"));
    }

    #[test]
    fn newer_than_installed() {
        let r = parse_releases(JSON, "larp").unwrap();
        assert_eq!(newer(&r, "larp-v1.3.1-rc.3-test.10").len(), 2);
        assert!(newer(&r, "larp-v1.3.1-rc.4-test.12").is_empty());
        assert_eq!(newer(&r, "unbekannt").len(), 1);
    }

    #[test]
    fn api_errors_are_told() {
        assert_eq!(parse_releases(r#"{"message":"API rate limit exceeded"}"#, "larp").unwrap_err(), "API rate limit exceeded");
        assert_eq!(utc_date("2026-12-11T05:40:12Z"), "11.12.2026 05:40");
    }
}
