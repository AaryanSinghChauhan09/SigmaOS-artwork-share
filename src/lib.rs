#![forbid(unsafe_code)]
//! SigmaOS-artwork-share — shared desktop artwork inventory.
//!
//! Detects installed artwork packages (mint-artwork, distro
//! backgrounds), shared artwork dirs, and per-package asset
//! counts so artwork can be shared/served consistently.

use std::collections::BTreeMap;
use std::path::Path;

/// Standard artwork roots with their purpose.
pub const ART_ROOTS: &[(&str, &str)] = &[
    ("/usr/share/backgrounds", "wallpapers"),
    ("/usr/share/pixmaps", "pixmaps"),
    ("/usr/share/icons", "icons"),
    ("/usr/share/cursors", "cursors"),
    ("/usr/share/sounds", "sounds"),
];

/// Image extensions.
pub const IMG: &[&str] = &["png", "jpg", "jpeg", "webp", "svg", "bmp", "gif", "xpm"];
pub const SND: &[&str] = &["ogg", "oga", "wav", "mp3", "flac"];

/// Count files by extension in a dir (one level).
pub fn count_by_ext(dir: &Path) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return m;
    };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_file() {
            continue;
        }
        if let Some(ext) = p.extension().and_then(|x| x.to_str()) {
            *m.entry(ext.to_lowercase()).or_insert(0) += 1;
        }
    }
    m
}

/// Count image vs sound assets in a root.
pub fn asset_counts(dir: &Path) -> (usize, usize) {
    let m = count_by_ext(dir);
    let imgs = IMG.iter().map(|e| m.get(*e).copied().unwrap_or(0)).sum();
    let snds = SND.iter().map(|e| m.get(*e).copied().unwrap_or(0)).sum();
    (imgs, snds)
}

/// Inventory all standard roots.
pub fn inventory() -> Vec<(String, String, usize, usize)> {
    ART_ROOTS
        .iter()
        .map(|(dir, purpose)| {
            let (imgs, snds) = asset_counts(Path::new(dir));
            (dir.to_string(), purpose.to_string(), imgs, snds)
        })
        .collect()
}

/// Detect artwork-related packages via dpkg.
pub fn artwork_packages() -> Vec<String> {
    let out = std::process::Command::new("dpkg-query")
        .args(["-W", "-f=${Package}\n"])
        .arg("*")
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .filter(|l| {
                let low = l.to_lowercase();
                low.contains("artwork")
                    || low.contains("wallpaper")
                    || low.contains("background")
                    || low.contains("icon-theme")
            })
            .map(str::to_string)
            .collect(),
        _ => vec![],
    }
}

/// Share-readiness: roots that exist and have images.
pub fn shareable() -> Vec<String> {
    ART_ROOTS
        .iter()
        .filter_map(|(dir, purpose)| {
            let (imgs, _) = asset_counts(Path::new(dir));
            if imgs > 0 {
                Some(format!("{dir} ({purpose}): {imgs} images"))
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn count_exts() {
        let d = std::env::temp_dir().join(format!("artshare-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("a.png"), "x").unwrap();
        fs::write(d.join("b.PNG"), "x").unwrap();
        fs::write(d.join("c.txt"), "x").unwrap();
        let m = count_by_ext(&d);
        assert_eq!(m.get("png"), Some(&2));
        assert_eq!(m.get("txt"), Some(&1));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn asset_counts_split() {
        let d = std::env::temp_dir().join(format!("artshare2-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("w.jpg"), "x").unwrap();
        fs::write(d.join("s.ogg"), "x").unwrap();
        let (i, s) = asset_counts(&d);
        assert_eq!((i, s), (1, 1));
        let _ = fs::remove_dir_all(&d);
    }
}
