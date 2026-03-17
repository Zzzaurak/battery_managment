use anyhow::Result;
use serde_json::json;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::logger::AppLogger;
use crate::models::{RootConfig, RuleHit};
use crate::utils::is_whitelisted;

pub struct Enforcer {
    cfg: RootConfig,
    last_action: HashMap<i32, Instant>,
}

impl Enforcer {
    pub fn new(cfg: RootConfig) -> Self {
        Self {
            cfg,
            last_action: HashMap::new(),
        }
    }

    pub fn apply(&mut self, logger: &mut AppLogger, hits: &[RuleHit]) -> Result<()> {
        for hit in hits {
            let cooling = self
                .last_action
                .get(&hit.pid)
                .map(|t| t.elapsed() < Duration::from_secs(self.cfg.monitor.cooldown_sec))
                .unwrap_or(false);
            if cooling {
                logger.event("skipped_cooldown", json!({"pid": hit.pid, "name": hit.name}))?;
                continue;
            }

            if is_whitelisted(
                &hit.name,
                "",
                &self.cfg.filters.whitelist_process_names,
                &self.cfg.filters.whitelist_paths,
            ) {
                logger.event("skipped_whitelist", json!({"pid": hit.pid, "name": hit.name}))?;
                continue;
            }

            if self.cfg.app.mode == "dry-run" || !self.cfg.actions.on_battery.enable_kill {
                logger.event(
                    "would_terminate",
                    json!({
                        "pid": hit.pid,
                        "name": hit.name,
                        "reason": hit.reason,
                        "cpu_percent": hit.cpu_percent,
                        "rss_mb": hit.rss_mb,
                        "power_score": hit.power_score
                    }),
                )?;
                self.last_action.insert(hit.pid, Instant::now());
                continue;
            }

            logger.event(
                "terminate_not_implemented",
                json!({"pid": hit.pid, "name": hit.name, "note": "Rust MVP keeps dry-run behavior"}),
            )?;
            self.last_action.insert(hit.pid, Instant::now());
        }
        Ok(())
    }
}
