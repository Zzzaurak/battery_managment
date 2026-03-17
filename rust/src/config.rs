use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use crate::models::{Profile, RootConfig, RuntimeTuning};

pub fn load_config(path: &Path) -> Result<(RootConfig, RuntimeTuning)> {
    let content = fs::read_to_string(path).with_context(|| format!("read config failed: {}", path.display()))?;
    let cfg: RootConfig = serde_yaml::from_str(&content).context("parse yaml failed")?;

    let profile = pick_profile(&cfg);
    let tuning = RuntimeTuning {
        poll_interval_sec: profile.poll_interval_sec,
        observe_window_sec: profile.observe_window_sec,
        score_threshold: profile.score_threshold,
        sustain_hits: profile.sustain_hits,
    };

    Ok((cfg, tuning))
}

fn pick_profile(cfg: &RootConfig) -> Profile {
    match cfg.monitor.profile.as_str() {
        "conservative" => cfg.profiles.conservative.clone(),
        "aggressive" => cfg.profiles.aggressive.clone(),
        _ => cfg.profiles.balanced.clone(),
    }
}
