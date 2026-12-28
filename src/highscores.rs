//! Persist high scores to disk, in the state folder.

use anyhow::Result;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

const FILENAME: &str = "highscores";

/// `$XDG_STATE_HOME/setrixtui`, on Windows `%LOCALAPPDATA%\setrixtui`.
fn state_dir() -> PathBuf {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    var("XDG_STATE_HOME")
        .or_else(|| if cfg!(windows) { var("LOCALAPPDATA") } else { None })
        .or_else(|| var("HOME").map(|home| home.join(".local").join("state")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("setrixtui")
}

/// Path to the high scores. Scores from upstream's place, the config folder,
/// move in once.
fn scores_path() -> PathBuf {
    let path = state_dir().join(FILENAME);
    let old = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .map(|base| base.join("setrixtui").join(FILENAME));
    if let Some(old) = old.filter(|old| old.is_file() && !path.exists()) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if fs::rename(&old, &path).is_err() {
            let _ = fs::copy(&old, &path);
        }
    }
    path
}

/// Load high scores from disk. Returns (endless, timed, clear); 0 on missing/parse error.
pub fn load_high_scores() -> (u32, u32, u32) {
    let content = match fs::read(scores_path()) {
        Ok(c) => c,
        Err(_) => return (0, 0, 0),
    };
    let mut endless = 0u32;
    let mut timed = 0u32;
    let mut clear = 0u32;
    for (i, line) in BufReader::new(&content[..]).lines().take(3).enumerate() {
        let n = line
            .ok()
            .as_ref()
            .and_then(|l| l.trim().parse::<u32>().ok())
            .unwrap_or(0);
        match i {
            0 => endless = n,
            1 => timed = n,
            2 => clear = n,
            _ => {}
        }
    }
    (endless, timed, clear)
}

/// Save high scores to disk. Creates the state folder if needed.
pub fn save_high_scores(endless: u32, timed: u32, clear: u32) -> Result<()> {
    let path = scores_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut f = fs::File::create(path)?;
    writeln!(f, "{}", endless)?;
    writeln!(f, "{}", timed)?;
    writeln!(f, "{}", clear)?;
    Ok(())
}
