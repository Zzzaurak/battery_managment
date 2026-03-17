mod config;
mod detector;
mod enforcer;
mod logger;
mod models;
mod power_monitor;
mod sampler;
mod utils;
mod visualizer;

use anyhow::Result;
use crossterm::event::{poll, read, Event, KeyCode};
use serde_json::json;
use std::path::Path;
use std::time::{Duration, Instant};

use config::load_config;
use detector::PowerScoreDetector;
use enforcer::Enforcer;
use logger::AppLogger;
use power_monitor::{on_battery, PowerStateTracker};
use sampler::ProcessSampler;
use visualizer::save_visualizations;

fn main() -> Result<()> {
    let config_path = Path::new("./config/config.yaml");
    let (cfg, tuning) = load_config(config_path)?;

    let mut logger = AppLogger::new(&cfg.logging.events_log, &cfg.logging.metrics_csv)?;
    logger.event(
        "service_started",
        json!({
            "name": cfg.app.name,
            "mode": cfg.app.mode,
            "on_battery": on_battery(),
            "profile": cfg.monitor.profile,
            "score_threshold": tuning.score_threshold,
            "sustain_hits": tuning.sustain_hits
        }),
    )?;

    let mut tracker = PowerStateTracker::new();
    let mut sampler = ProcessSampler::new();
    sampler.warmup_cpu();

    let mut detector = PowerScoreDetector::new(cfg.clone(), &tuning);
    let mut enforcer = Enforcer::new(cfg.clone());

    let mut all_samples = Vec::new();
    let mut observing_until = Instant::now();
    let mut next_sample_at = Instant::now();

    loop {
        if poll(Duration::from_millis(10))? {
            if let Event::Key(k) = read()? {
                if k.code == KeyCode::Char('q') {
                    logger.event("quit_by_user", json!({"key": "q"}))?;
                    break;
                }
            }
        }

        if let Some((old, new)) = tracker.poll_transition() {
            logger.event("power_state_changed", json!({"old_on_battery": old, "new_on_battery": new}))?;
            if new {
                observing_until = Instant::now() + Duration::from_secs(tuning.observe_window_sec);
                next_sample_at = Instant::now();
                logger.event("observe_window_started", json!({"duration_sec": tuning.observe_window_sec}))?;
            } else {
                logger.event("observe_window_stopped", json!({}))?;
            }
        }

        let now = Instant::now();
        if on_battery() && now <= observing_until && now >= next_sample_at {
            let mut samples = sampler.sample_processes();
            let hits = detector.evaluate(&mut samples);
            logger.append_metrics(&samples)?;
            all_samples.extend(samples);

            if !hits.is_empty() {
                logger.event("rule_hits", json!({"count": hits.len()}))?;
                enforcer.apply(&mut logger, &hits)?;
            }
            next_sample_at = now + Duration::from_secs(tuning.poll_interval_sec);
        }

        std::thread::sleep(Duration::from_secs(cfg.monitor.ac_check_interval_sec));
    }

    let files = save_visualizations(&all_samples, &cfg, tuning.poll_interval_sec)?;
    if files.is_empty() {
        logger.event("visualization_skipped", json!({"reason": "no_high_power_process"}))?;
    } else {
        logger.event(
            "visualization_saved",
            json!({"files": files.iter().map(|p| p.display().to_string()).collect::<Vec<_>>() }),
        )?;
    }

    Ok(())
}
