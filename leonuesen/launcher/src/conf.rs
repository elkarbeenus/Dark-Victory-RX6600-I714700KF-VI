//! The launcher's two files, shared with AppRun:
//! - `larp.conf`: `KEY=value` lines (AppRun reads them with `KEY="value"` or `KEY=value`).
//! - `larp-settings.ini`: `key = value` lines that AppRun writes into larp's settings.ini.
//!
//! Unknown lines are kept as they are, so AppRun and the window can both write the files.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Writes `data` to `path` through a temporary file in the same folder.
pub fn write_atomic(path: &Path, data: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp-launcher");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)
}

/// `larp.conf`: shell-style `KEY=value`.
#[derive(Debug, Clone)]
pub struct KvFile {
    pub path: PathBuf,
    lines: Vec<String>,
}

fn kv_key(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let eq = t.find('=')?;
    let k = &t[..eq];
    (!k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then_some(k)
}

impl KvFile {
    pub fn load(path: &Path) -> Self {
        let lines = fs::read_to_string(path)
            .map(|s| s.lines().map(str::to_string).collect())
            .unwrap_or_default();
        Self { path: path.to_path_buf(), lines }
    }

    /// The last value of `key`, without surrounding quotes and spaces (as AppRun's `conf_get`).
    pub fn get(&self, key: &str) -> Option<String> {
        self.lines.iter().rev().find_map(|l| {
            if kv_key(l)? != key {
                return None;
            }
            let v = l.trim_start()[key.len() + 1..].trim();
            let v = v.strip_prefix('"').unwrap_or(v);
            let v = v.strip_suffix('"').unwrap_or(v);
            Some(v.to_string())
        })
    }

    /// Sets `key` (one line, at the end), or drops it with `None`.
    pub fn set(&mut self, key: &str, value: Option<&str>) {
        self.lines.retain(|l| kv_key(l) != Some(key));
        if let Some(v) = value {
            let v = v.replace('"', "");
            let simple = !v.is_empty()
                && v.chars().all(|c| c.is_ascii_alphanumeric() || "._-+:/,".contains(c));
            self.lines.push(if simple { format!("{key}={v}") } else { format!("{key}=\"{v}\"") });
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let mut s = self.lines.join("\n");
        s.push('\n');
        write_atomic(&self.path, &s)
    }
}

/// `larp-settings.ini`: `key = value`.
#[derive(Debug, Clone)]
pub struct IniFile {
    pub path: PathBuf,
    lines: Vec<String>,
}

fn ini_key(line: &str) -> Option<&str> {
    let t = line.trim_start();
    if t.starts_with(';') || t.starts_with('#') || t.starts_with('[') {
        return None;
    }
    let eq = t.find('=')?;
    let k = t[..eq].trim();
    (!k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then_some(k)
}

impl IniFile {
    pub fn load(path: &Path) -> Self {
        let lines = fs::read_to_string(path)
            .map(|s| s.lines().map(str::to_string).collect())
            .unwrap_or_default();
        Self { path: path.to_path_buf(), lines }
    }

    /// The first word of the last value of `key` (as AppRun's `user_ini_get`).
    pub fn get(&self, key: &str) -> Option<String> {
        self.lines.iter().rev().find_map(|l| {
            if ini_key(l)? != key {
                return None;
            }
            let v = l[l.find('=')? + 1..].trim();
            Some(v.split_whitespace().next().unwrap_or("").to_string())
        })
    }

    pub fn set(&mut self, key: &str, value: Option<&str>) {
        self.lines.retain(|l| ini_key(l) != Some(key));
        if let Some(v) = value.filter(|v| !v.is_empty()) {
            self.lines.push(format!("{key} = {v}"));
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let mut s = self.lines.join("\n");
        if !s.is_empty() {
            s.push('\n');
        }
        write_atomic(&self.path, &s)
    }
}

/// Everything the window shows and changes, with AppRun's defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub profile: String,
    pub fg: String,
    pub cap: String,
    pub overlay: String,
    pub menu: bool,
    pub vpass: bool,
    /// "" = the profile decides (auto on RDNA 4), "on", "off".
    pub bvh4: String,
    pub pack: bool,
    /// LARP_ALIAS_OVERLAP_LIMIT (water edge fix, 8 GB cards).
    pub waterfix: bool,
    /// LARP_KEPT_MIPS_MB, "" = larp's default.
    pub kept_mips: String,
    /// LARP_LINUX_INHIBIT_IDLE: keep the screen awake while the game runs.
    pub keep_awake: bool,
    /// "" = found beside the AppImage.
    pub game: String,
    /// "" = Proton Experimental.
    pub protonpath: String,
    /// "" = default folders.
    pub home_dir: String,
    pub cache_dir: String,
    pub backup_on_start: bool,
    /// "" = `<base>/backups`.
    pub backup_dir: String,
    pub backup_keep: u32,
    pub update_check: bool,
    pub gui_scale: f32,
    // larp-settings.ini
    pub vignette: bool,
    pub film_grain: bool,
    pub lens_flares: bool,
    /// "" = the title's own field of view.
    pub fov: String,
}

fn flag(v: Option<String>, default: bool) -> bool {
    match v.as_deref() {
        Some("1") | Some("on") | Some("true") => true,
        Some("0") | Some("off") | Some("false") => false,
        _ => default,
    }
}

impl Settings {
    pub fn load(conf: &KvFile, ini: &IniFile) -> Self {
        let s = |k: &str, d: &str| conf.get(k).filter(|v| !v.is_empty()).unwrap_or_else(|| d.to_string());
        Self {
            profile: s("PROFILE", "auto"),
            fg: s("FG", "off"),
            cap: s("CAP", "auto"),
            overlay: s("OVERLAY", "small"),
            menu: flag(conf.get("MENU"), true),
            vpass: flag(conf.get("VPASS"), false),
            bvh4: match conf.get("BVH4").as_deref() {
                Some("on") | Some("1") => "on".into(),
                Some("off") | Some("0") => "off".into(),
                _ => String::new(),
            },
            pack: flag(conf.get("PACK"), false),
            waterfix: flag(conf.get("WATERFIX"), false),
            keep_awake: flag(conf.get("KEEP_AWAKE"), true),
            kept_mips: s("KEPT_MIPS", "").chars().filter(|c| c.is_ascii_digit()).collect(),
            game: s("GAME", ""),
            protonpath: s("PROTONPATH", ""),
            home_dir: s("HOME_DIR", ""),
            cache_dir: s("CACHE_DIR", ""),
            backup_on_start: flag(conf.get("BACKUP_ON_START"), true),
            backup_dir: s("BACKUP_DIR", ""),
            backup_keep: conf.get("BACKUP_KEEP").and_then(|v| v.parse().ok()).filter(|n| *n > 0).unwrap_or(10),
            update_check: flag(conf.get("UPDATE_CHECK"), true),
            gui_scale: conf.get("GUI_SCALE").and_then(|v| v.parse().ok()).filter(|f: &f32| (0.75..=2.5).contains(f)).unwrap_or(1.0),
            vignette: ini.get("vignette").as_deref() != Some("off"),
            film_grain: ini.get("film_grain").as_deref() != Some("off"),
            lens_flares: ini.get("lens_flares").as_deref() != Some("off"),
            fov: ini.get("fov_third_on_foot").filter(|v| v != "default").unwrap_or_default(),
        }
    }

    /// Writes every value; empty strings drop their key so AppRun takes its default.
    pub fn store(&self, conf: &mut KvFile, ini: &mut IniFile) {
        let opt = |v: &str| (!v.is_empty()).then(|| v.to_string());
        let b = |v: bool| Some(if v { "1" } else { "0" }.to_string());
        let pairs: [(&str, Option<String>); 20] = [
            ("PROFILE", Some(self.profile.clone())),
            ("FG", Some(self.fg.clone())),
            ("CAP", Some(self.cap.clone())),
            ("OVERLAY", Some(self.overlay.clone())),
            ("MENU", b(self.menu)),
            ("VPASS", b(self.vpass)),
            ("BVH4", opt(&self.bvh4)),
            ("PACK", b(self.pack)),
            ("WATERFIX", b(self.waterfix)),
            ("KEPT_MIPS", opt(&self.kept_mips)),
            ("KEEP_AWAKE", b(self.keep_awake)),
            ("GAME", opt(&self.game)),
            ("PROTONPATH", opt(&self.protonpath)),
            ("HOME_DIR", opt(&self.home_dir)),
            ("CACHE_DIR", opt(&self.cache_dir)),
            ("BACKUP_ON_START", b(self.backup_on_start)),
            ("BACKUP_DIR", opt(&self.backup_dir)),
            ("BACKUP_KEEP", Some(self.backup_keep.to_string())),
            ("UPDATE_CHECK", b(self.update_check)),
            ("GUI_SCALE", Some(format!("{:.2}", self.gui_scale))),
        ];
        for (k, v) in pairs {
            conf.set(k, v.as_deref());
        }
        let off = |on: bool| (!on).then_some("off");
        ini.set("vignette", off(self.vignette));
        ini.set("film_grain", off(self.film_grain));
        ini.set("lens_flares", off(self.lens_flares));
        let fov = opt(&self.fov);
        ini.set("fov_third_on_foot", fov.as_deref());
        ini.set("fov_third_vehicle", fov.as_deref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("leonuesen-conf-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn kv_reads_apprun_lines_and_keeps_unknown_ones() {
        let d = tmp("kv");
        let p = d.join("larp.conf");
        fs::write(&p, "# comment\nPROFILE=6600xt\nGAME=\"/run/media/x/My Games/files/game_scarlett_master.exe\"\nOWN=keep me\nFG=fsr\nFG=mvfg\n").unwrap();
        let mut f = KvFile::load(&p);
        assert_eq!(f.get("FG").as_deref(), Some("mvfg"));
        assert_eq!(f.get("GAME").as_deref(), Some("/run/media/x/My Games/files/game_scarlett_master.exe"));
        f.set("FG", Some("off"));
        f.set("PROTONPATH", Some("/home/deck/.steam/steam/steamapps/common/Proton - Experimental"));
        f.set("PROFILE", None);
        f.save().unwrap();
        let s = fs::read_to_string(&p).unwrap();
        assert!(s.contains("# comment\n") && s.contains("OWN=keep me\n"));
        assert!(s.contains("FG=off\n") && !s.contains("mvfg") && !s.contains("PROFILE"));
        assert!(s.contains("PROTONPATH=\"/home/deck/.steam/steam/steamapps/common/Proton - Experimental\"\n"));
        assert_eq!(KvFile::load(&p).get("PROTONPATH").as_deref(), Some("/home/deck/.steam/steam/steamapps/common/Proton - Experimental"));
    }

    #[test]
    fn settings_round_trip_with_defaults() {
        let d = tmp("settings");
        let mut conf = KvFile::load(&d.join("larp.conf"));
        let mut ini = IniFile::load(&d.join("larp-settings.ini"));
        let s = Settings::load(&conf, &ini);
        assert_eq!((s.profile.as_str(), s.fg.as_str(), s.cap.as_str()), ("auto", "off", "auto"));
        assert!(s.menu && s.backup_on_start && s.vignette && s.update_check);
        assert_eq!(s.backup_keep, 10);
        let mut t = s.clone();
        t.profile = "9070".into();
        t.vignette = false;
        t.fov = "100".into();
        t.bvh4 = "on".into();
        t.waterfix = true;
        t.kept_mips = "1024".into();
        t.keep_awake = false;
        t.game = "/a b/files/game_scarlett_master.exe".into();
        t.store(&mut conf, &mut ini);
        conf.save().unwrap();
        ini.save().unwrap();
        let ini_text = fs::read_to_string(&ini.path).unwrap();
        assert!(ini_text.contains("vignette = off\n") && ini_text.contains("fov_third_vehicle = 100\n"));
        assert!(!ini_text.contains("film_grain"));
        let back = Settings::load(&KvFile::load(&conf.path), &IniFile::load(&ini.path));
        assert_eq!(back, t);
    }
}
