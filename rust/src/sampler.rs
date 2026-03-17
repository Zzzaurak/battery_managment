use chrono::Local;
use std::collections::HashMap;
use std::time::Instant;
use sysinfo::{PidExt, ProcessExt, System, SystemExt};

use crate::models::ProcessSample;

pub struct ProcessSampler {
    sys: System,
    last_io: HashMap<i32, (u64, u64, Instant)>,
}

impl ProcessSampler {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        Self {
            sys,
            last_io: HashMap::new(),
        }
    }

    pub fn warmup_cpu(&mut self) {
        self.sys.refresh_processes();
    }

    pub fn sample_processes(&mut self) -> Vec<ProcessSample> {
        self.sys.refresh_processes();
        let now = Instant::now();
        let ts = Local::now().to_rfc3339();
        let mut out = Vec::new();
        let mut seen = HashMap::new();

        for (pid, proc_) in self.sys.processes() {
            let pid_i = pid.as_u32() as i32;
            seen.insert(pid_i, true);

            let du = proc_.disk_usage();
            let (read_b, write_b) = (du.total_read_bytes, du.total_written_bytes);

            let (read_mb_s, write_mb_s) = if let Some((last_r, last_w, last_t)) = self.last_io.get(&pid_i) {
                let dt = now.duration_since(*last_t).as_secs_f32().max(1e-6);
                (
                    ((read_b.saturating_sub(*last_r)) as f32) / 1024.0 / 1024.0 / dt,
                    ((write_b.saturating_sub(*last_w)) as f32) / 1024.0 / 1024.0 / dt,
                )
            } else {
                (0.0, 0.0)
            };

            self.last_io.insert(pid_i, (read_b, write_b, now));

            out.push(ProcessSample {
                timestamp: ts.clone(),
                pid: pid_i,
                name: proc_.name().to_string(),
                cpu_percent: proc_.cpu_usage(),
                rss_mb: (proc_.memory() as f32) / 1024.0,
                disk_read_mb_s: read_mb_s.max(0.0),
                disk_write_mb_s: write_mb_s.max(0.0),
                exe: proc_.exe().to_string_lossy().to_string(),
                username: String::new(),
                create_time: proc_.start_time(),
                cpu_norm: 0.0,
                memory_norm: 0.0,
                disk_read_norm: 0.0,
                disk_write_norm: 0.0,
                power_score: 0.0,
                is_high_power: false,
            });
        }

        self.last_io.retain(|k, _| seen.contains_key(k));
        out
    }
}
