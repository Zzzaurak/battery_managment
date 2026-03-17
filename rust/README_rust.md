# power-guard-rs

`power-guard-rs` 是 Python 版守护程序的 Rust 重构版本，目标是更低常驻开销和更稳定的长期运行。

## 目录说明

- `rust/src/`：Rust 主程序和模块
- `rust/config/config.yaml`：Rust 版配置
- `rust/logs/`：运行日志和图像输出目录
- `python/`：原 Python 版完整保留

## 环境准备（Windows）

### 1) 安装 Rust（MSVC 工具链）

```powershell
winget install -e --id Rustlang.Rustup --accept-source-agreements --accept-package-agreements
```

### 2) 配置镜像（国内推荐）

项目内已包含 `rust/.cargo/config.toml`，将 crates.io 指向 rsproxy。再设置 rustup 下载镜像：

```powershell
[Environment]::SetEnvironmentVariable('RUSTUP_DIST_SERVER','https://rsproxy.cn','User')
[Environment]::SetEnvironmentVariable('RUSTUP_UPDATE_ROOT','https://rsproxy.cn/rustup','User')
[Environment]::SetEnvironmentVariable('CARGO_REGISTRIES_CRATES_IO_PROTOCOL','sparse','User')
```

### 3) 安装 stable 工具链

```powershell
$env:RUSTUP_DIST_SERVER='https://rsproxy.cn'
$env:RUSTUP_UPDATE_ROOT='https://rsproxy.cn/rustup'
& "$env:USERPROFILE\.cargo\bin\rustup.exe" toolchain install stable-x86_64-pc-windows-msvc
```

### 4) 验证安装

```powershell
& "$env:USERPROFILE\.cargo\bin\rustup.exe" show
& "$env:USERPROFILE\.cargo\bin\rustc.exe" --version
& "$env:USERPROFILE\.cargo\bin\cargo.exe" --version
```

## 构建与运行

```powershell
& "$env:USERPROFILE\.cargo\bin\cargo.exe" check
& "$env:USERPROFILE\.cargo\bin\cargo.exe" run
```
or
```powershell
& cargo check
& cargo run
```

运行时按 `q` 退出。退出后只保存图像，不弹窗。

## 配置与调参

配置文件：`rust/config/config.yaml`

### 快速调参（最常用）

- `monitor.profile`：`conservative | balanced | aggressive`
- `monitor.ac_check_interval_sec`：电源状态检查间隔
- `monitor.cooldown_sec`：同一 PID 的动作冷却秒数

### 如何切换 profile

1. 打开 `rust/config/config.yaml`
2. 修改：

```yaml
monitor:
  profile: aggressive
```

3. 重启程序生效

三个档位参数在 `profiles` 节点中定义：

- `poll_interval_sec`：采样间隔
- `observe_window_sec`：断电后观察窗口
- `score_threshold`：高耗电阈值
- `sustain_hits`：连续命中次数

档位用途（已按此思路调参）：

- `conservative`：长时间后台耗电观察（慢采样 + 长窗口 + 严格判定）
- `balanced`：适中模式（默认）
- `aggressive`：短时间耗电测试（快采样 + 短窗口 + 敏感判定）

当前默认参数：

- `conservative`: `poll_interval_sec=20`, `observe_window_sec=7200`, `score_threshold=0.65`, `sustain_hits=8`
- `balanced`: `poll_interval_sec=8`, `observe_window_sec=900`, `score_threshold=0.40`, `sustain_hits=4`
- `aggressive`: `poll_interval_sec=2`, `observe_window_sec=120`, `score_threshold=0.20`, `sustain_hits=2`

### 细粒度调参（评分模型）

路径：`rules.scoring`

- `enabled_metrics`
  - `cpu`
  - `memory`
  - `disk_read`
  - `disk_write`
- `thresholds`
  - `cpu_percent`
  - `memory_mb`
  - `disk_read_mb_s`
  - `disk_write_mb_s`
- `weights`
  - `cpu`
  - `memory`
  - `disk_read`
  - `disk_write`

当某指标关闭后，其余开启项会自动做权重归一化。

## 判定逻辑（耗电较多）

对每个采样进程：

1. 计算归一化值（0~2 封顶）
2. 按启用项加权求 `power_score`
3. `power_score >= score_threshold` 记为一次命中
4. 同一进程连续命中 `sustain_hits` 次，判定为高耗电

## 图像与日志输出

输出目录由 `visualization.output_dir` 控制（默认 `./logs`）：

- `high_power_processes_top.png`：Top 进程累计耗电分
- `high_power_processes_breakdown.png`：分项贡献堆叠图（未加权分项）

日志：

- 事件日志：`logs/events.log`
- 指标日志：`logs/metrics.csv`

## 当前状态说明

- 已实现：断电监听、采样、加权评分、连续命中、`q` 退出、图像保存
- 当前 `enforcer` 以 `dry-run` 路径为主（真实终止逻辑后续增强）

## Python 模块映射

- `python/src/main.py` -> `rust/src/main.rs`
- `python/src/power_monitor.py` -> `rust/src/power_monitor.rs`
- `python/src/sampler.py` -> `rust/src/sampler.rs`
- `python/src/detector.py` -> `rust/src/detector.rs`
- `python/src/enforcer.py` -> `rust/src/enforcer.rs`
- `python/src/loggerx.py` -> `rust/src/logger.rs`
- `python/src/visualizer.py` -> `rust/src/visualizer.rs`
