# battery_managment / python

笔记本在断电后自动监控高耗电进程，支持多指标加权“耗电分”，并在退出时将图表保存到本地（不弹窗）。

## 主要能力

- 监听 AC -> Battery 切换
- 采样进程指标：CPU、内存、磁盘读速率、磁盘写速率、线程数
- 可按开关启用/禁用每个检测项
- 使用加权模型计算 `power_score`（耗电分）
- 使用阈值 + 连续命中次数判定高耗电
- 支持按 `q` 退出
- 退出后保存图像（`savefig`），不使用 `show`

## 安装（在 `python/` 目录执行）

```powershell
python -m venv .venv
.\.venv\Scripts\Activate.ps1
python -m pip install --upgrade pip
pip install -r requirements.txt
```

## 启动与关闭

启动：

```powershell
python -m src.main --config .\config\config.yaml
```

或：

```powershell
.\scripts\run_local.ps1
```

关闭：

- 推荐：在运行终端按 `q`
- 备用：`Ctrl + C`

## Profile 与调参

编辑 `config/config.yaml` 的 `monitor`：

- `profile`: `conservative | balanced | aggressive`
- `ac_check_interval_sec`: 电源状态轮询间隔
- `cooldown_sec`: 同一 PID 动作冷却时间

常用调节参数在 `profiles` 下：

- `poll_interval_sec`: 采样间隔
- `observe_window_sec`: 断电后观察窗口
- `score_threshold`: 耗电分阈值
- `sustain_hits`: 连续命中次数

### 如何切换 conservative / balanced / aggressive

1. 打开 `config/config.yaml`
2. 修改 `monitor.profile` 为目标档位（例如 `aggressive`）
3. 保存后重启程序生效

示例：

```yaml
monitor:
  profile: aggressive
```

档位建议（按用途）：

- `conservative`：长时间后台耗电观察（采样慢、窗口长、判定严格）
- `balanced`：适中模式（默认）
- `aggressive`：短时间耗电测试（采样快、窗口短、判定敏感）

当前默认参数：

- `conservative`: `poll_interval_sec=20`, `observe_window_sec=7200`, `score_threshold=0.65`, `sustain_hits=8`
- `balanced`: `poll_interval_sec=8`, `observe_window_sec=900`, `score_threshold=0.40`, `sustain_hits=4`
- `aggressive`: `poll_interval_sec=2`, `observe_window_sec=120`, `score_threshold=0.20`, `sustain_hits=2`

## 多指标开关与加权

路径：`rules.scoring`

- `enabled_metrics`：手动开关每个检测项
  - `cpu`
  - `memory`
  - `disk_read`
  - `disk_write`
  - `threads`
- `thresholds`：每个检测项的判定尺度
- `weights`：每个检测项的权重

当某检测项关闭时，系统会对已启用项自动重归一化权重。

## 判定逻辑（耗电较多）

1. 每次采样先把各项指标归一化（0~2 封顶）
2. 计算：

```text
power_score =
  cpu_norm * w_cpu +
  memory_norm * w_memory +
  disk_read_norm * w_disk_read +
  disk_write_norm * w_disk_write +
  thread_norm * w_threads
```

3. 若 `power_score >= monitor.score_threshold` 记为命中
4. 同一进程连续命中 `monitor.sustain_hits` 次，判定为“耗电较多”

## 图像输出（仅保存）

程序结束后，自动保存两张图到 `visualization.output_dir`（默认 `./logs`）：

- `high_power_processes_top.png`：Top 进程总耗电分
- `high_power_processes_breakdown.png`：分项贡献堆叠图（未加权分项，用于看各资源活跃来源）

说明：当前仅使用 `savefig` 保存，不调用 `show`。

## 日志与数据

- 事件日志：`logs/events.log`
- 指标明细：`logs/metrics.csv`
  - 包含原始指标、归一化值、`power_score`、是否高耗电

## 安全建议

- 默认 `app.mode: dry-run`
- 建议先观察 1-2 天再考虑开启 `enforce`
- 逐步完善白名单，避免误处理常用/关键进程
