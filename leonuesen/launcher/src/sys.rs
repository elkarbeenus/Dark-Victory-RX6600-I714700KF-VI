//! What AppRun tells the window (environment), and small system helpers.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const GAME_EXE: &str = "game_scarlett_master.exe";
pub const REPO: &str = "elkarbeenus/Dark-Victory-RX6600-I714700KF-VI";

#[derive(Debug, Clone)]
pub struct Ctx {
    pub conf: PathBuf,
    pub user_ini: PathBuf,
    pub base: PathBuf,
    /// The mounted AppDir (profiles, icon); empty when run on its own.
    pub here: PathBuf,
    pub appimage: Option<PathBuf>,
    pub version: String,
    pub line: String,
    pub card_label: String,
    pub vram_mb: u64,
    pub auto_profile: String,
    pub rdna4: bool,
    pub mesa: String,
    /// The game AppRun found beside the AppImage (empty: none).
    pub game_found: String,
    pub title_id: String,
}

fn var(k: &str) -> Option<String> {
    env::var(k).ok().filter(|v| !v.is_empty())
}

pub fn home() -> PathBuf {
    var("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/tmp"))
}

impl Ctx {
    pub fn from_env() -> Self {
        let cfg = var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config")).join("leonuesen");
        let data = var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share"));
        let vram_mb = var("LEONUESEN_VRAM_MB").and_then(|v| v.parse().ok()).unwrap_or(0);
        Self {
            conf: var("LEONUESEN_CONF").map(PathBuf::from).unwrap_or_else(|| cfg.join("larp.conf")),
            user_ini: var("LEONUESEN_USER_INI").map(PathBuf::from).unwrap_or_else(|| cfg.join("larp-settings.ini")),
            base: var("LEONUESEN_BASE").map(PathBuf::from).unwrap_or_else(|| data.join("leonuesen/larp")),
            here: var("LEONUESEN_HERE").map(PathBuf::from).unwrap_or_default(),
            appimage: var("APPIMAGE").map(PathBuf::from),
            version: var("LEONUESEN_VERSION").unwrap_or_else(|| "unbekannt".into()),
            line: var("LEONUESEN_LINE").unwrap_or_else(|| "larp".into()),
            card_label: var("LEONUESEN_CARD_LABEL").unwrap_or_else(|| "unbekannt".into()),
            vram_mb,
            auto_profile: var("LEONUESEN_AUTO_PROFILE").unwrap_or_else(|| if vram_mb >= 12000 { "9070" } else { "6600xt" }.into()),
            rdna4: var("LEONUESEN_RDNA4").is_some(),
            mesa: var("LEONUESEN_MESA").unwrap_or_default(),
            game_found: var("LEONUESEN_GAME_FOUND").unwrap_or_default(),
            title_id: var("LEONUESEN_TITLE_ID").unwrap_or_else(|| "7952987A".into()),
        }
    }

    pub fn vram_gb(&self) -> u64 {
        (self.vram_mb + 512) / 1024
    }

    pub fn home_dir(&self, setting: &str) -> PathBuf {
        if setting.is_empty() { self.base.join("home") } else { PathBuf::from(setting) }
    }

    pub fn cache_dir(&self, home_setting: &str, setting: &str) -> PathBuf {
        if setting.is_empty() { self.home_dir(home_setting).join("cache") } else { PathBuf::from(setting) }
    }

    /// The title's profile folder: `saves/`, `storage/` and larp's `settings.ini`.
    pub fn profile_dir(&self, home_setting: &str) -> PathBuf {
        self.home_dir(home_setting).join("data").join(&self.title_id)
    }

    pub fn backup_dir(&self, setting: &str) -> PathBuf {
        if setting.is_empty() { self.base.join("backups") } else { PathBuf::from(setting) }
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.base.join("logs")
    }
}

/// The game in `dir` or `dir/files`.
pub fn game_in(dir: &Path) -> Option<PathBuf> {
    [dir.to_path_buf(), dir.join("files")].into_iter().map(|d| d.join(GAME_EXE)).find(|p| p.is_file())
}

/// A chosen path: the exe itself, its folder, or the folder above `files/`.
pub fn resolve_game(path: &str) -> Option<PathBuf> {
    let p = PathBuf::from(path.trim());
    if p.is_file() && p.file_name().is_some_and(|n| n == GAME_EXE) {
        return Some(p);
    }
    game_in(&p)
}

/// Steam library folders (as AppRun's `steam_libs`).
pub fn steam_libs() -> Vec<PathBuf> {
    let steam = home().join(".local/share/Steam");
    let mut libs = vec![steam.clone()];
    if let Ok(vdf) = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
        for line in vdf.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("\"path\"") {
                let p = rest.trim().trim_matches('"').replace("\\\\", "\\");
                if !p.is_empty() && !libs.iter().any(|l| l == Path::new(&p)) {
                    libs.push(PathBuf::from(p));
                }
            }
        }
    }
    libs
}

/// Every Proton with an executable `proton`: Steam's own and compatibilitytools.d (GE and others).
pub fn find_protons() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    let mut add = |dir: PathBuf, only_proton: bool| {
        let Ok(rd) = fs::read_dir(&dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if only_proton && !name.starts_with("Proton") {
                continue;
            }
            if p.join("proton").is_file() && !out.iter().any(|(_, q)| q == &p) {
                out.push((name, p));
            }
        }
    };
    for lib in steam_libs() {
        add(lib.join("steamapps/common"), true);
    }
    add(home().join(".local/share/Steam/compatibilitytools.d"), false);
    add(home().join(".steam/root/compatibilitytools.d"), false);
    out.sort_by(|a, b| {
        let rank = |n: &str| if n.contains("Experimental") { 0 } else { 1 };
        rank(&a.0).cmp(&rank(&b.0)).then(b.0.cmp(&a.0))
    });
    out
}

pub fn open_path(p: &Path) {
    let _ = fs::create_dir_all(if p.extension().is_some() { p.parent().unwrap_or(p) } else { p });
    let _ = Command::new("xdg-open").arg(p).spawn();
}

/// kdialog's folder dialog (blocks until closed). `None`: closed or no kdialog.
pub fn pick_folder(title: &str, start: &Path) -> Option<PathBuf> {
    let out = Command::new("kdialog").arg("--title").arg(title).arg("--getexistingdirectory").arg(start).output().ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !s.is_empty()).then(|| PathBuf::from(s))
}

pub fn has_kdialog() -> bool {
    env::var_os("PATH").is_some_and(|paths| env::split_paths(&paths).any(|d| d.join("kdialog").is_file()))
}

/// Size in bytes and number of files under `p`.
pub fn dir_stats(p: &Path) -> (u64, u64) {
    let (mut size, mut files) = (0u64, 0u64);
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                stack.push(e.path());
            } else {
                size += m.len();
                files += 1;
            }
        }
    }
    (size, files)
}

pub fn human_size(b: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{b} B") } else { format!("{v:.1} {}", U[i]).replace('.', ",") }
}

/// Local time as text, through `date` (no time-zone tables in the binary).
pub fn local_time(secs: u64, fmt: &str) -> String {
    Command::new("date")
        .arg("-d")
        .arg(format!("@{secs}"))
        .arg(format!("+{fmt}"))
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| secs.to_string())
}

pub fn now_stamp() -> String {
    Command::new("date")
        .arg("+%F_%H-%M-%S")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0).to_string()
        })
}

/// A start-menu entry for the AppImage (so Steam's "Add a non-Steam game" lists it).
pub fn install_desktop_entry(ctx: &Ctx) -> Result<PathBuf, String> {
    let app = ctx.appimage.clone().ok_or("nur aus dem AppImage heraus möglich")?;
    let share = var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".local/share"));
    let icon_dir = share.join("icons/hicolor/scalable/apps");
    fs::create_dir_all(&icon_dir).map_err(|e| e.to_string())?;
    let icon_src = ctx.here.join("leonuesen-larp.svg");
    if icon_src.is_file() {
        fs::copy(&icon_src, icon_dir.join("leonuesen-larp.svg")).map_err(|e| e.to_string())?;
    }
    let apps = share.join("applications");
    fs::create_dir_all(&apps).map_err(|e| e.to_string())?;
    let file = apps.join("leonuesen-larp.desktop");
    let exec = app.to_string_lossy().replace('"', "\\\"");
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=Leonuesen larp\nComment=Startet das Spiel mit larp über Proton\nExec=\"{exec}\"\nIcon=leonuesen-larp\nTerminal=false\nCategories=Game;\n"
    );
    fs::write(&file, text).map_err(|e| e.to_string())?;
    Ok(file)
}

/// Packs the logs for a bug report into the home folder.
pub fn pack_logs(ctx: &Ctx, home_setting: &str) -> Result<PathBuf, String> {
    let out = home().join(format!("leonuesen-larp-logs-{}.tar.gz", now_stamp()));
    let home_dir = ctx.home_dir(home_setting);
    let mut args: Vec<(PathBuf, String)> = Vec::new();
    for (dir, name) in [
        (home_dir.clone(), "play.log"),
        (home_dir.clone(), "play.prev.log"),
        (ctx.base.clone(), "logs"),
        (ctx.profile_dir(home_setting), "settings.ini"),
    ] {
        if dir.join(name).exists() {
            args.push((dir, name.to_string()));
        }
    }
    if args.is_empty() {
        return Err("noch keine Logs vorhanden".into());
    }
    let mut cmd = Command::new("tar");
    cmd.arg("-czf").arg(&out);
    for (dir, name) in &args {
        cmd.arg("-C").arg(dir).arg(name);
    }
    let st = cmd.status().map_err(|e| e.to_string())?;
    if st.success() { Ok(out) } else { Err(format!("tar meldet {st}")) }
}

/// Empties the cache folder, only when it is the launcher's own (inside the data folder).
pub fn clear_cache(ctx: &Ctx, home_setting: &str, cache_setting: &str) -> Result<u64, String> {
    let cache = ctx.cache_dir(home_setting, cache_setting);
    let own = cache.starts_with(&ctx.base) && cache != ctx.base && cache.file_name().is_some_and(|n| n == "cache");
    if !own {
        return Err(format!("{} ist ein eigener Ordner, bitte von Hand leeren", cache.display()));
    }
    let (size, _) = dir_stats(&cache);
    let rd = fs::read_dir(&cache).map_err(|e| e.to_string())?;
    for e in rd.flatten() {
        let p = e.path();
        let r = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
        r.map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(size)
}

/// The last lines of `starts.log`.
pub fn last_starts(ctx: &Ctx, n: usize) -> Vec<String> {
    let text = fs::read_to_string(ctx.logs_dir().join("starts.log")).unwrap_or_default();
    let lines: Vec<String> = text.lines().filter(|l| !l.starts_with("  ")).map(str::to_string).collect();
    lines[lines.len().saturating_sub(n)..].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_is_found_in_the_folder_or_files() {
        let d = std::env::temp_dir().join(format!("leonuesen-sys-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("x/files")).unwrap();
        fs::write(d.join("x/files").join(GAME_EXE), "").unwrap();
        let exe = d.join("x/files").join(GAME_EXE);
        assert_eq!(resolve_game(d.join("x").to_str().unwrap()), Some(exe.clone()));
        assert_eq!(resolve_game(d.join("x/files").to_str().unwrap()), Some(exe.clone()));
        assert_eq!(resolve_game(exe.to_str().unwrap()), Some(exe));
        assert_eq!(resolve_game(d.to_str().unwrap()), None);
    }

    #[test]
    fn sizes_read_well() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1,5 KB");
        assert_eq!(human_size(3 * 1024 * 1024 * 1024), "3,0 GB");
    }
}
