use std::fs;
use std::path::{Path, PathBuf};
use std::{error::Error, io};
const WHITELIST_EXT: &[&str] = &["conf", "yaml", "rasi", "jsonc", "toml", "lua", "json"];
const WHITELIST_NAMES: &[&str] = &["config", "zshrc", "gitconfig", "bashrc"];
const BLACKLIST_EXT: &[&str] = &[
    "log", "tmp", "pid", "swp", "swo", "lock", "bak", "old", "orig",
];
const BLACKLIST_NAMES: &[&str] = &[
    ".local",
    ".cache",
    "void-packages",
    "zen",
    ".var",
    ".git",
    ".mozilla",
    "Applications",
    "Logs",
    "dotnet",
    ".dotnet",
    ".cargo",
    "build",
    "Projects",
    ".cmake",
    ".oh-my-zsh",
    "platform-tools",
    "AmneziaVPN",
    ".steam",
    "obs-studio",
    "libreoffice",
    "unity3d",
    "AmneziaVPN.ORG",
    "dotpack",
    "dotfiles",
    "lazy-lock.json",
    "lazyvim.json",
    "vesktop",
    "OpenTabletDriver",
];

fn should_skip(path: &Path) -> bool {
    let name = path.file_name().and_then(|s| s.to_str());
    let ext = path.extension().and_then(|s| s.to_str());

    name.is_some_and(|n| BLACKLIST_NAMES.contains(&n))
        || ext.is_some_and(|e| BLACKLIST_EXT.contains(&e))
}

fn is_config_candidate(path: &Path) -> bool {
    if path.is_dir() {
        return false;
    }
    let name = path.file_name().and_then(|s| s.to_str());
    let ext = path.extension().and_then(|s| s.to_str());

    name.is_some_and(|n| WHITELIST_NAMES.contains(&n.strip_prefix('.').unwrap_or(n)))
        || ext.is_some_and(|e| WHITELIST_EXT.contains(&e.strip_prefix('.').unwrap_or(e)))
}

fn scan_dir(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if should_skip(&path) {
            continue;
        }

        if is_config_candidate(&path) {
            out.push(path);
        } else if recursive && path.is_dir() {
            scan_dir(&path, true, out)?;
        }
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let home = std::env::var("HOME")?;
    let home = PathBuf::from(home);

    let mut res: Vec<PathBuf> = Vec::new();

    if home.join(".config").exists() {
        scan_dir(&home.join(".config"), true, &mut res)?;
    }
    if home.exists() {
        scan_dir(&home, false, &mut res)?;
    }

    res.sort();
    res.dedup();
    for p in &res {
        println!("{}", p.display());
    }

    Ok(())
}
