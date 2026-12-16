use std::{collections::BTreeMap as Map, fs, path::PathBuf};
pub fn local(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(name)
}
pub fn old() -> PathBuf {
    local("Yozakura")
}
pub fn lines(name: &str) -> Vec<String> {
    let path = old().join(format!("{name}.txt"));
    fs::read_to_string(&path)
        .or_else(|_| fs::read_to_string(path.with_extension("txt.bak")))
        .unwrap_or_default()
        .trim_start_matches('\u{feff}')
        .lines()
        .map(String::from)
        .collect()
}
pub fn hex(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    u32::from_str_radix(s, 16).ok()
}
pub const PI: &str = include_str!("../data/themes.txt");
pub const NAMES: &str = include_str!("../data/colors.txt");
pub const LANG: &str = include_str!("../data/lang.txt");
pub const KEYS: [(&str, &str); 5] = [
    (
        "preferences",
        "zoom alpha art dynamic visual icons floating night gaming",
    ),
    (
        "hub",
        "islandOn hoverBar cursor overlay altSpace notify profile focus rest",
    ),
    ("monitor", "cpu temp ram gpu gtemp shade manual"),
    ("island", "iw ih ia lyrics wave events"),
    ("position", "x y"),
];
type Snapshot = Map<String, String>;
fn read_profile(path: &std::path::Path) -> std::io::Result<Option<Snapshot>> {
    use std::io::{Error, ErrorKind};
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let values: Map<String, serde_json::Value> = serde_json::from_slice(&bytes)?;
    let mut result = Map::new();
    for (key, value) in values {
        let v = match value {
            serde_json::Value::String(s) => s,
            serde_json::Value::Number(_) | serde_json::Value::Bool(_) => value.to_string(),
            _ => return Err(Error::new(ErrorKind::InvalidData, "Unsupported setting")),
        };
        result.insert(key, v);
    }
    Ok(Some(result))
}
pub struct Config {
    baseline: Snapshot,
    pub data: Map<String, String>,
    colors: Map<&'static str, u32>,
    dict: Map<&'static str, Vec<&'static str>>,
    pub lang: usize,
}
impl Config {
    pub fn load() -> Self {
        let mut d = Map::new();
        for (f, ks) in KEYS {
            for (k, v) in ks.split_whitespace().zip(lines(f)) {
                d.insert(k.into(), v);
            }
        }
        if let Some((x, y)) = lines("position").first().and_then(|v| v.split_once(',')) {
            d.insert("x".into(), x.into());
            d.insert("y".into(), y.into());
        }
        d.insert(
            "routes".into(),
            (!old().join("windows-controls.off").exists()).to_string(),
        );
        for f in ["appearance", "colors"] {
            for s in lines(f) {
                if let Some((k, v)) = s.split_once('=') {
                    d.insert(k.into(), v.into());
                }
            }
        }
        for f in [
            "locations",
            "language",
            "wallpaper",
            "favorites",
            "bar-pins",
            "bar-icons",
            "hidden-apps",
        ] {
            if old().join(format!("{f}.txt")).exists() {
                d.insert(f.into(), lines(f).join("\n"));
            }
        }
        let path = local("Yozakura-Rust/settings.json");
        // A saved Rust configuration is a full snapshot. Missing keys mean reset.
        if let Ok(Some(saved)) = read_profile(&path) {
            d = saved;
        }
        let colors = NAMES
            .lines()
            .filter_map(|s| {
                let mut t = s.split('|');
                Some((t.next()?, hex(t.next()?)?))
            })
            .collect();
        let dict = LANG
            .lines()
            .filter_map(|s| Some((s.split('|').next()?, s.split('|').collect())))
            .collect();
        let lang = match d.get("language").map(String::as_str) {
            Some("pl-PL") => 1,
            Some("fr-FR") => 2,
            _ => 0,
        };
        Self {
            baseline: d.clone(),
            data: d,
            colors,
            dict,
            lang,
        }
    }
    pub fn save(&mut self) -> std::io::Result<()> {
        self.save_at(&local("Yozakura-Rust"))
    }
    fn save_at(&mut self, path: &std::path::Path) -> std::io::Result<()> {
        fs::create_dir_all(path)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path.join("settings.lock"))?;
        lock.try_lock().map_err(std::io::Error::from)?;
        let target = path.join("settings.json");
        // Apply only this instance's edits, including explicit resets.
        let mut merged = read_profile(&target)?.unwrap_or_else(|| self.data.clone());
        for key in self.baseline.keys() {
            if !self.data.contains_key(key) {
                merged.remove(key);
            }
        }
        for (key, v) in &self.data {
            if self.baseline.get(key) != Some(v) {
                merged.insert(key.clone(), v.clone());
            }
        }
        let tmp = path.join(format!("settings.{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(&merged)?)?;
        fs::rename(tmp, target)?;
        self.baseline.clone_from(&self.data);
        Ok(())
    }
    pub fn set(&mut self, k: &str, v: impl ToString) {
        self.data.insert(k.into(), v.to_string());
    }
    pub fn s(&self, k: &str) -> &str {
        self.data.get(k).map(String::as_str).unwrap_or("")
    }
    pub fn n(&self, k: &str, default: i32) -> i32 {
        self.s(k).parse().unwrap_or(default)
    }
    pub fn on(&self, k: &str) -> bool {
        self.data
            .get(k)
            .map(|s| s.eq_ignore_ascii_case("true"))
            .unwrap_or(!matches!(
                k,
                "manual" | "labels" | "cinema" | "icons" | "paused" | "hidden"
            ))
    }
    pub fn list(&self, k: &str) -> Vec<String> {
        self.s(k).lines().map(String::from).collect()
    }
    pub fn flip(&mut self, k: &str, s: &str) {
        let mut v = self.list(k);
        if v.iter().any(|a| a == s) {
            v.retain(|a| a != s)
        } else {
            v.push(s.into())
        }
        self.set(k, v.join("\n"))
    }
    pub fn tr<'a>(&self, s: &'a str) -> &'a str {
        self.dict
            .get(s)
            .and_then(|v| v.get(self.lang))
            .copied()
            .unwrap_or(s)
    }
    pub fn c(&self, k: &str) -> u32 {
        if let Some(v) = hex(self.s(k)) {
            return v;
        }
        let mix = |a, b, n| blend(self.c(a), self.c(b), n, 1000);
        let link = match k {
            "PreviewText" => "Paper",
            "PlayerA" => return mix("Panel", "Accent", 153),
            "PanelHover" => return mix("Soft", "Accent", 140),
            "Active" => return mix("Panel", "Accent", 220),
            "ActiveHover" => return mix("Panel", "Accent", 320),
            "WaveC" => return blend(self.c("WaveD"), 0xffffff, 45, 100),
            "WaveD" | "MusicHover" => {
                return blend(
                    self.colors["Music"],
                    self.c("Music"),
                    if k == "WaveD" { 56 } else { 48 },
                    100,
                )
            }
            "Echo" => return blend(0x869dcc, self.c("Music"), 28, 100),
            "BarBg" | "Island" => "Panel",
            "BarInk" | "Head" | "IslandHover" => "PanelText",
            "BarAccent" | "Rim" | "Level" | "IslandPlay" => "Accent",
            "BarHover" => "PanelHover",
            "BarIdle" | "Detail" | "Silence" => "PanelMuted",
            "GlassTint" | "TrayIcon" => "Secondary",
            "GlassLight" | "Knob" => "Paper",
            "TrayText" => "Main",
            "TrayHint" => "Muted",
            "Tile" => "PanelField",
            "Symbol" | "IslandSkip" | "Sound" => "PanelIcon",
            "Track" => "Slider",
            "Thumb" => "Knob",
            "Artist" | "Position" => "Music",
            _ => "",
        };
        if !link.is_empty() {
            return self.c(link);
        }
        let fallback = match k {
            "Panel" | "StartBg" => "Base",
            "PanelField" | "StartField" => "Field",
            "StartFooter" => "Card",
            "PanelText" | "StartText" => "Main",
            "PanelMuted" => "Muted",
            "PanelIcon" => "Secondary",
            _ => "",
        };
        hex(self.s(fallback))
            .or_else(|| self.colors.get(k).copied())
            .unwrap_or(0xf2b2ce)
    }
    pub fn preset(&mut self, row: &str) {
        for k in self.colors.keys() {
            self.data.remove(*k);
        }
        for (ks, val) in [
            "Base StartBg Panel Tray Preview Hud Island",
            "Field Tile Soft StartField PanelField StartFooter Card PlayerB",
            "Primary Accent Music",
            "Main Paper",
            "Secondary PanelIcon",
        ]
        .iter()
        .zip(row.split(',').skip(1))
        {
            for k in ks.split_whitespace() {
                self.set(k, val);
            }
        }
    }
}
pub fn blend(a: u32, b: u32, n: i32, total: i32) -> u32 {
    let n = n.clamp(0, total) as u32;
    let total = total as u32;
    let component = |shift: u32| {
        (((a >> shift) & 255) * (total - n) + ((b >> shift) & 255) * n + total / 2) / total
    };
    component(16) << 16 | component(8) << 8 | component(0)
}
#[cfg(test)]
mod tests {
    #[test]
    fn inherited_palette() {
        let mut c = Config::load();
        c.preset("");
        c.set("Panel", "000000");
        c.set("Accent", "FFFFFF");
        assert_eq!(c.c("PlayerA"), 0x272727);
        c.set("PlayerA", "102030");
        assert_eq!(c.c("PlayerA"), 0x102030);
        for row in PI.lines() {
            c.preset(row);
            for name in c.colors.keys() {
                assert!(c.c(name) <= 0xffffff);
            }
        }
    }
    use super::*;
    #[test]
    fn assets() {
        let mut c = Config::load();
        assert_eq!(c.colors.len(), 88);
        assert_eq!(PI.lines().count(), 14);
        c.preset("");
        c.set("Panel", "#123456");
        assert_eq!(c.c("BarBg"), 0x123456);
        assert_eq!(hex("AAA"), None);
        c.lang = 1;
        assert_eq!(c.tr("Taskbar"), "Pasek zadań");
    }
    #[test]
    fn snapshot_preserves_resets() {
        let dir = std::env::temp_dir().join(format!("yozakura-config-test-{}", std::process::id()));
        let mut cfg = Config::load();
        cfg.data.clear();
        cfg.set("x", 100);
        cfg.set("Base", "#A02030");
        cfg.save_at(&dir).unwrap();
        cfg.data.remove("x");
        cfg.data.remove("Base");
        cfg.set("language", "fr-FR");
        cfg.save_at(&dir).unwrap();
        let file = dir.join("settings.json");
        let saved: Map<String, String> = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert_eq!(cfg.data, saved);
        let mut other = Config::load();
        other.data.clone_from(&cfg.data);
        other.baseline.clone_from(&cfg.data);
        cfg.set("focus", 47);
        cfg.save_at(&dir).unwrap();
        other.set("language", "pl-PL");
        other.save_at(&dir).unwrap();
        let merged = read_profile(&file).unwrap().unwrap();
        assert_eq!(merged["focus"], "47");
        assert_eq!(merged["language"], "pl-PL");
        fs::write(&file, br#"{"language":"pl-PL","focus":25}"#).unwrap();
        other.set("alpha", 80);
        other.save_at(&dir).unwrap();
        assert_eq!(read_profile(&file).unwrap().unwrap()["focus"], "25");
        fs::write(&file, b"{bad").unwrap();
        assert!(cfg.save_at(&dir).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"{bad");
        fs::remove_file(dir.join("settings.lock")).unwrap();
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn lists() {
        let mut c = Config::load();
        c.set("favorites", "a\nb");
        c.flip("favorites", "a");
        assert_eq!(c.s("favorites"), "b");
    }
}
