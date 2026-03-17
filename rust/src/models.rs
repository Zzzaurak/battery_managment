use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct ProcessSample {
    pub timestamp: String,
    pub pid: i32,
    pub name: String,
    pub cpu_percent: f32,
    pub rss_mb: f32,
    pub disk_read_mb_s: f32,
    pub disk_write_mb_s: f32,
    pub exe: String,
    pub username: String,
    pub create_time: u64,
    pub cpu_norm: f32,
    pub memory_norm: f32,
    pub disk_read_norm: f32,
    pub disk_write_norm: f32,
    pub power_score: f32,
    pub is_high_power: bool,
}

#[derive(Debug, Clone)]
pub struct RuleHit {
    pub pid: i32,
    pub name: String,
    pub reason: String,
    pub cpu_percent: f32,
    pub rss_mb: f32,
    pub power_score: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RootConfig {
    pub app: AppConfig,
    pub monitor: MonitorConfig,
    pub profiles: Profiles,
    pub rules: RulesConfig,
    pub actions: ActionsConfig,
    pub filters: FiltersConfig,
    pub logging: LoggingConfig,
    pub visualization: VisualizationConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub name: String,
    pub mode: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MonitorConfig {
    pub profile: String,
    pub ac_check_interval_sec: u64,
    pub cooldown_sec: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Profiles {
    pub conservative: Profile,
    pub balanced: Profile,
    pub aggressive: Profile,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Profile {
    pub poll_interval_sec: u64,
    pub observe_window_sec: u64,
    pub score_threshold: f32,
    pub sustain_hits: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RulesConfig {
    pub scoring: ScoringConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScoringConfig {
    pub enabled_metrics: EnabledMetrics,
    pub thresholds: Thresholds,
    pub weights: Weights,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EnabledMetrics {
    pub cpu: bool,
    pub memory: bool,
    pub disk_read: bool,
    pub disk_write: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Thresholds {
    pub cpu_percent: f32,
    pub memory_mb: f32,
    pub disk_read_mb_s: f32,
    pub disk_write_mb_s: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Weights {
    pub cpu: f32,
    pub memory: f32,
    pub disk_read: f32,
    pub disk_write: f32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActionsConfig {
    pub on_battery: ActionOnBattery,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActionOnBattery {
    pub enable_kill: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FiltersConfig {
    pub whitelist_process_names: Vec<String>,
    pub whitelist_paths: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    pub events_log: String,
    pub metrics_csv: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VisualizationConfig {
    pub top_n: usize,
    pub min_energy_score: f32,
    pub output_dir: String,
}

#[derive(Debug, Clone)]
pub struct RuntimeTuning {
    pub poll_interval_sec: u64,
    pub observe_window_sec: u64,
    pub score_threshold: f32,
    pub sustain_hits: u32,
}
