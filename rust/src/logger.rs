use anyhow::Result;
use chrono::Local;
use csv::Writer;
use serde_json::json;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::models::ProcessSample;

pub struct AppLogger {
    event_file: File,
    metrics_path: PathBuf,
}

impl AppLogger {
    pub fn new(events_log: &str, metrics_csv: &str) -> Result<Self> {
        let event_path = Path::new(events_log);
        if let Some(p) = event_path.parent() {
            fs::create_dir_all(p)?;
        }
        let event_file = OpenOptions::new().create(true).append(true).open(event_path)?;

        let metrics_path = PathBuf::from(metrics_csv);
        if let Some(p) = metrics_path.parent() {
            fs::create_dir_all(p)?;
        }
        if !metrics_path.exists() {
            let mut w = Writer::from_path(&metrics_path)?;
            w.write_record([
                "timestamp",
                "pid",
                "name",
                "cpu_percent",
                "rss_mb",
                "disk_read_mb_s",
                "disk_write_mb_s",
                "cpu_norm",
                "memory_norm",
                "disk_read_norm",
                "disk_write_norm",
                "power_score",
                "is_high_power",
                "exe",
                "username",
                "create_time",
            ])?;
            w.flush()?;
        }

        Ok(Self {
            event_file,
            metrics_path,
        })
    }

    pub fn event(&mut self, event_type: &str, payload: serde_json::Value) -> Result<()> {
        let row = json!({
            "ts": Local::now().to_rfc3339(),
            "event": event_type,
            "payload": payload
        });
        writeln!(self.event_file, "{}", row)?;
        Ok(())
    }

    pub fn append_metrics(&self, samples: &[ProcessSample]) -> Result<()> {
        if samples.is_empty() {
            return Ok(());
        }
        let file = OpenOptions::new().append(true).open(&self.metrics_path)?;
        let mut w = Writer::from_writer(file);
        for s in samples {
            w.write_record([
                s.timestamp.clone(),
                s.pid.to_string(),
                s.name.clone(),
                format!("{:.2}", s.cpu_percent),
                format!("{:.2}", s.rss_mb),
                format!("{:.4}", s.disk_read_mb_s),
                format!("{:.4}", s.disk_write_mb_s),
                format!("{:.4}", s.cpu_norm),
                format!("{:.4}", s.memory_norm),
                format!("{:.4}", s.disk_read_norm),
                format!("{:.4}", s.disk_write_norm),
                format!("{:.4}", s.power_score),
                if s.is_high_power { "1".into() } else { "0".into() },
                s.exe.clone(),
                s.username.clone(),
                s.create_time.to_string(),
            ])?;
        }
        w.flush()?;
        Ok(())
    }
}
