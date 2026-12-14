//! Save backups: `saves/` and `storage/` of the title's profile folder as
//! `saves-<YYYY-MM-DD_HH-MM-SS>-<kind>.tar.gz` (AppRun writes the `auto` ones before each start).
//!
//! Restoring and importing follow larp's save migration rule: never merge slots. The current
//! folders are backed up first, then replaced as a whole.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

pub const PARTS: [&str; 2] = ["saves", "storage"];

#[derive(Debug, Clone, PartialEq)]
pub struct Backup {
    pub path: PathBuf,
    pub name: String,
    /// "auto", "manuell", "vor-wiederherstellung", "vor-import", or "" for an older name.
    pub kind: String,
    pub size: u64,
    pub mtime: u64,
}

impl Backup {
    pub fn kind_label(&self) -> &'static str {
        match self.kind.as_str() {
            "auto" => "vor Spielstart",
            "manuell" => "von Hand",
            "vor-wiederherstellung" => "vor Wiederherstellen",
            "vor-import" => "vor Import",
            _ => "Sicherung",
        }
    }
}

fn kind_of(name: &str) -> String {
    let stem = name.strip_prefix("saves-").and_then(|s| s.strip_suffix(".tar.gz")).unwrap_or("");
    // 2026-12-11_06-30-00 is 19 characters, then "-<kind>"
    let kind = stem.get(20..).unwrap_or("");
    // a second backup in the same second gets "-2", "-3", ...
    match kind.rsplit_once('-') {
        Some((k, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => k.to_string(),
        _ => kind.to_string(),
    }
}

/// Backups in `dir`, newest first.
pub fn list(dir: &Path) -> Vec<Backup> {
    let mut v: Vec<Backup> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if !(name.starts_with("saves-") && name.ends_with(".tar.gz")) {
                return None;
            }
            let m = e.metadata().ok()?;
            Some(Backup {
                path: e.path(),
                kind: kind_of(&name),
                name,
                size: m.len(),
                mtime: m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0),
            })
        })
        .collect();
    v.sort_by(|a, b| b.name.cmp(&a.name));
    v
}

pub fn has_saves(profile: &Path) -> bool {
    profile.join("saves").is_dir()
}

/// Packs `saves/` and `storage/` (those present) into a new backup. `stamp`: `YYYY-MM-DD_HH-MM-SS`.
pub fn create(profile: &Path, dir: &Path, kind: &str, stamp: &str) -> Result<PathBuf, String> {
    let parts: Vec<&str> = PARTS.iter().copied().filter(|p| profile.join(p).is_dir()).collect();
    if parts.is_empty() {
        return Err(format!("keine Spielstände in {}", profile.display()));
    }
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut file = dir.join(format!("saves-{stamp}-{kind}.tar.gz"));
    let mut n = 2;
    while file.exists() {
        file = dir.join(format!("saves-{stamp}-{kind}-{n}.tar.gz"));
        n += 1;
    }
    let part = file.with_extension("part");
    let st = Command::new("tar").arg("-czf").arg(&part).arg("-C").arg(profile).args(&parts).status().map_err(|e| e.to_string())?;
    if !st.success() || fs::metadata(&part).map(|m| m.len()).unwrap_or(0) == 0 {
        let _ = fs::remove_file(&part);
        return Err(format!("tar konnte {} nicht packen", profile.display()));
    }
    fs::rename(&part, &file).map_err(|e| e.to_string())?;
    Ok(file)
}

/// Removes `saves/` and `storage/` of `profile`, but only after a successful backup of them.
fn clear_after_backup(profile: &Path, dir: &Path, kind: &str, stamp: &str) -> Result<Option<PathBuf>, String> {
    let safety = if PARTS.iter().any(|p| profile.join(p).exists()) { Some(create(profile, dir, kind, stamp)?) } else { None };
    for p in PARTS {
        let d = profile.join(p);
        if d.exists() {
            fs::remove_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
    }
    Ok(safety)
}

/// Puts a backup back. The current folders are backed up first (`vor-wiederherstellung`).
pub fn restore(backup: &Path, profile: &Path, dir: &Path, stamp: &str) -> Result<Option<PathBuf>, String> {
    fs::create_dir_all(profile).map_err(|e| e.to_string())?;
    let tmp = profile.join(".leonuesen-restore");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let st = Command::new("tar").arg("-xzf").arg(backup).arg("-C").arg(&tmp).status().map_err(|e| e.to_string())?;
    if !st.success() || !tmp.join("saves").is_dir() {
        let _ = fs::remove_dir_all(&tmp);
        return Err("die Sicherung ist beschädigt oder enthält keine Spielstände".into());
    }
    let safety = clear_after_backup(profile, dir, "vor-wiederherstellung", stamp).inspect_err(|_| {
        let _ = fs::remove_dir_all(&tmp);
    })?;
    for p in PARTS {
        if tmp.join(p).is_dir() {
            fs::rename(tmp.join(p), profile.join(p)).map_err(|e| e.to_string())?;
        }
    }
    let _ = fs::remove_dir_all(&tmp);
    Ok(safety)
}

/// The folder with both `saves/` and `storage/`: the chosen one, or its `<title id>/`.
pub fn import_source(chosen: &Path, title_id: &str) -> Option<PathBuf> {
    [chosen.to_path_buf(), chosen.join(title_id), chosen.join("data").join(title_id)]
        .into_iter()
        .find(|d| d.join("saves").is_dir() && d.join("storage").is_dir())
}

/// Copies `saves/` and `storage/` from another profile (larp's migration steps: both folders, no merge).
pub fn import(source: &Path, profile: &Path, dir: &Path, stamp: &str) -> Result<Option<PathBuf>, String> {
    if source == profile {
        return Err("Quelle und Ziel sind derselbe Ordner".into());
    }
    if !(source.join("saves").is_dir() && source.join("storage").is_dir()) {
        return Err(format!("{} hat nicht beide Ordner saves/ und storage/", source.display()));
    }
    fs::create_dir_all(profile).map_err(|e| e.to_string())?;
    let safety = clear_after_backup(profile, dir, "vor-import", stamp)?;
    for p in PARTS {
        let st = Command::new("cp").arg("-a").arg(source.join(p)).arg(profile).status().map_err(|e| e.to_string())?;
        if !st.success() {
            return Err(format!("Kopieren von {p}/ fehlgeschlagen; die vorherigen Spielstände liegen in der Sicherung"));
        }
    }
    Ok(safety)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("leonuesen-backup-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn profile_with(d: &Path, slot: &str) -> PathBuf {
        let p = d.join("7952987A");
        fs::create_dir_all(p.join("saves/slot")).unwrap();
        fs::create_dir_all(p.join("storage/settings")).unwrap();
        fs::write(p.join("saves/slot/data.bin"), slot).unwrap();
        fs::write(p.join("storage/settings/s.xml"), "x").unwrap();
        fs::write(p.join("settings.ini"), "keep").unwrap();
        p
    }

    #[test]
    fn create_list_and_restore() {
        let d = tmp("restore");
        let profile = profile_with(&d, "one");
        let backups = d.join("backups");
        let b1 = create(&profile, &backups, "manuell", "2026-12-11_06-00-00").unwrap();
        fs::write(profile.join("saves/slot/data.bin"), "two").unwrap();
        let l = list(&backups);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].kind, "manuell");
        let safety = restore(&b1, &profile, &backups, "2026-12-11_07-00-00").unwrap().unwrap();
        assert_eq!(fs::read_to_string(profile.join("saves/slot/data.bin")).unwrap(), "one");
        assert_eq!(fs::read_to_string(profile.join("settings.ini")).unwrap(), "keep");
        assert!(safety.to_string_lossy().ends_with("2026-12-11_07-00-00-vor-wiederherstellung.tar.gz"));
        let l = list(&backups);
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].kind, "vor-wiederherstellung");
        assert!(!profile.join(".leonuesen-restore").exists());
    }

    #[test]
    fn a_broken_backup_changes_nothing() {
        let d = tmp("broken");
        let profile = profile_with(&d, "mine");
        fs::write(d.join("saves-2026-12-11_06-00-00-auto.tar.gz"), "not a tar").unwrap();
        assert!(restore(&d.join("saves-2026-12-11_06-00-00-auto.tar.gz"), &profile, &d.join("b"), "s").is_err());
        assert_eq!(fs::read_to_string(profile.join("saves/slot/data.bin")).unwrap(), "mine");
    }

    #[test]
    fn import_replaces_both_folders_after_a_backup() {
        let d = tmp("import");
        let src_root = tmp("import-src");
        let source = profile_with(&src_root, "theirs");
        fs::write(source.join("saves/slot/extra.bin"), "e").unwrap();
        let profile = profile_with(&d, "mine");
        fs::write(profile.join("saves/slot/old-only.bin"), "o").unwrap();
        assert_eq!(import_source(&src_root, "7952987A"), Some(source.clone()));
        let safety = import(&source, &profile, &d.join("b"), "2026-12-11_08-00-00").unwrap();
        assert!(safety.is_some());
        assert_eq!(fs::read_to_string(profile.join("saves/slot/data.bin")).unwrap(), "theirs");
        assert!(profile.join("saves/slot/extra.bin").exists());
        assert!(!profile.join("saves/slot/old-only.bin").exists(), "no merge");
        assert_eq!(fs::read_to_string(profile.join("settings.ini")).unwrap(), "keep");
    }

    #[test]
    fn names_give_the_kind() {
        assert_eq!(kind_of("saves-2026-12-11_06-30-00-auto.tar.gz"), "auto");
        assert_eq!(kind_of("saves-2026-12-11_06-30-00-vor-import.tar.gz"), "vor-import");
        assert_eq!(kind_of("saves-x.tar.gz"), "");
    }
}
