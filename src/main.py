from __future__ import annotations

import argparse
import sys
import time
from pathlib import Path

import yaml

from .detector import PowerScoreDetector
from .enforcer import Enforcer
from .loggerx import append_metrics, ensure_metrics_csv, log_event, setup_event_logger
from .power_monitor import PowerStateTracker, get_on_battery
from .sampler import ProcessSampler
from .visualizer import save_visualizations

if sys.platform == "win32":
    import msvcrt


def load_config(config_path: str) -> dict:
    with Path(config_path).open("r", encoding="utf-8") as f:
        cfg = yaml.safe_load(f)

    profile_name = str(cfg.get("monitor", {}).get("profile", "balanced"))
    profiles = cfg.get("profiles", {})
    profile_cfg = profiles.get(profile_name, {})
    tuning = cfg.setdefault("monitor", {})

    for key in ["poll_interval_sec", "observe_window_sec", "score_threshold", "sustain_hits"]:
        if key in profile_cfg:
            tuning[key] = profile_cfg[key]

    return cfg


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="power-guard")
    parser.add_argument("--config", default="./config/config.yaml", help="Path to config YAML")
    return parser.parse_args()


def run_loop(cfg: dict) -> None:
    logger = setup_event_logger(cfg)
    metrics_path = ensure_metrics_csv(cfg)

    detector = PowerScoreDetector(cfg)
    enforcer = Enforcer(cfg, logger)
    tracker = PowerStateTracker()
    sampler = ProcessSampler()

    monitor_cfg = cfg.get("monitor", {})
    ac_check_interval = float(monitor_cfg.get("ac_check_interval_sec", 2))
    poll_interval = float(monitor_cfg.get("poll_interval_sec", 5))
    observe_window = int(monitor_cfg.get("observe_window_sec", 180))

    log_event(
        logger,
        "service_started",
        on_battery=get_on_battery(),
        mode=cfg.get("app", {}).get("mode", "dry-run"),
        profile=monitor_cfg.get("profile", "balanced"),
        score_threshold=monitor_cfg.get("score_threshold", 1.0),
        sustain_hits=monitor_cfg.get("sustain_hits", 3),
    )
    sampler.warmup_cpu()

    all_samples = []
    observing_until = 0.0
    next_sample_ts = 0.0

    try:
        while True:
            if sys.platform == "win32" and msvcrt.kbhit():
                key = msvcrt.getwch().lower()
                if key == "q":
                    log_event(logger, "quit_by_user", key="q")
                    break

            changed, old = tracker.poll_transition()
            now = time.time()
            on_battery = get_on_battery()

            if changed:
                log_event(logger, "power_state_changed", old_on_battery=old, new_on_battery=on_battery)
                if on_battery:
                    observing_until = now + observe_window
                    next_sample_ts = now
                    log_event(logger, "observe_window_started", duration_sec=observe_window)
                else:
                    observing_until = 0.0
                    log_event(logger, "observe_window_stopped")

            if on_battery and now <= observing_until and now >= next_sample_ts:
                samples = sampler.sample_processes()
                hits = detector.evaluate(samples)
                all_samples.extend(samples)
                append_metrics(metrics_path, samples)
                if hits:
                    log_event(logger, "rule_hits", count=len(hits))
                    enforcer.apply(hits)
                next_sample_ts = now + poll_interval

            time.sleep(ac_check_interval)
    finally:
        out_files = save_visualizations(all_samples, cfg, poll_interval)
        if out_files:
            log_event(logger, "visualization_saved", files=[str(p) for p in out_files], samples=len(all_samples))
        else:
            log_event(logger, "visualization_skipped", reason="no_high_power_process")


def main() -> None:
    args = parse_args()
    cfg = load_config(args.config)
    run_loop(cfg)


if __name__ == "__main__":
    main()
