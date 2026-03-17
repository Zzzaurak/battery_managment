use std::collections::HashMap;

use crate::models::{ProcessSample, RootConfig, RuleHit, RuntimeTuning};
use crate::utils::clamp_ratio;

pub struct PowerScoreDetector {
    score_threshold: f32,
    sustain_hits: u32,
    hit_count: HashMap<i32, u32>,
    cfg: RootConfig,
}

impl PowerScoreDetector {
    pub fn new(cfg: RootConfig, tuning: &RuntimeTuning) -> Self {
        Self {
            score_threshold: tuning.score_threshold,
            sustain_hits: tuning.sustain_hits,
            hit_count: HashMap::new(),
            cfg,
        }
    }

    pub fn evaluate(&mut self, samples: &mut [ProcessSample]) -> Vec<RuleHit> {
        let mut alive = HashMap::new();
        for s in samples.iter() {
            alive.insert(s.pid, true);
        }
        self.hit_count.retain(|pid, _| alive.contains_key(pid));

        let mut hits = Vec::new();
        for s in samples.iter_mut() {
            let score = self.score_sample(s);
            let c = self.hit_count.entry(s.pid).or_insert(0);
            if score >= self.score_threshold {
                *c += 1;
            } else {
                *c = 0;
            }

            if *c >= self.sustain_hits {
                hits.push(RuleHit {
                    pid: s.pid,
                    name: s.name.clone(),
                    reason: "power_score".to_string(),
                    cpu_percent: s.cpu_percent,
                    rss_mb: s.rss_mb,
                    power_score: s.power_score,
                });
            }
        }
        hits
    }

    fn score_sample(&self, s: &mut ProcessSample) -> f32 {
        let sc = &self.cfg.rules.scoring;
        let mut active = Vec::new();
        if sc.enabled_metrics.cpu {
            active.push(("cpu", sc.weights.cpu));
        }
        if sc.enabled_metrics.memory {
            active.push(("memory", sc.weights.memory));
        }
        if sc.enabled_metrics.disk_read {
            active.push(("disk_read", sc.weights.disk_read));
        }
        if sc.enabled_metrics.disk_write {
            active.push(("disk_write", sc.weights.disk_write));
        }

        let sum_w: f32 = active.iter().map(|(_, w)| *w).sum::<f32>().max(1e-6);
        let norm_w = |k: &str| active.iter().find(|(name, _)| *name == k).map(|(_, w)| *w / sum_w).unwrap_or(0.0);

        s.cpu_norm = if sc.enabled_metrics.cpu {
            clamp_ratio(s.cpu_percent, sc.thresholds.cpu_percent)
        } else {
            0.0
        };
        s.memory_norm = if sc.enabled_metrics.memory {
            clamp_ratio(s.rss_mb, sc.thresholds.memory_mb)
        } else {
            0.0
        };
        s.disk_read_norm = if sc.enabled_metrics.disk_read {
            clamp_ratio(s.disk_read_mb_s, sc.thresholds.disk_read_mb_s)
        } else {
            0.0
        };
        s.disk_write_norm = if sc.enabled_metrics.disk_write {
            clamp_ratio(s.disk_write_mb_s, sc.thresholds.disk_write_mb_s)
        } else {
            0.0
        };

        s.power_score = s.cpu_norm * norm_w("cpu")
            + s.memory_norm * norm_w("memory")
            + s.disk_read_norm * norm_w("disk_read")
            + s.disk_write_norm * norm_w("disk_write");
        s.is_high_power = s.power_score >= self.score_threshold;
        s.power_score
    }
}
