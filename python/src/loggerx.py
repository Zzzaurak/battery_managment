from __future__ import annotations

import csv
import json
import logging
from logging.handlers import RotatingFileHandler
from pathlib import Path

from .models import ProcessSample


CSV_HEADER = [
    "timestamp",
    "pid",
    "name",
    "cpu_percent",
    "rss_mb",
    "disk_read_mb_s",
    "disk_write_mb_s",
    "thread_count",
    "cpu_norm",
    "memory_norm",
    "disk_read_norm",
    "disk_write_norm",
    "thread_norm",
    "power_score",
    "is_high_power",
    "exe",
    "username",
    "create_time",
]


def setup_event_logger(cfg: dict) -> logging.Logger:
    log_cfg = cfg.get("logging", {})
    log_path = Path(log_cfg.get("events_log", "./logs/events.log"))
    log_path.parent.mkdir(parents=True, exist_ok=True)

    logger = logging.getLogger("power_guard")
    logger.setLevel(getattr(logging, str(log_cfg.get("level", "INFO")).upper(), logging.INFO))
    logger.handlers.clear()

    rotate_bytes = int(log_cfg.get("rotate_mb", 10)) * 1024 * 1024
    keep_files = int(log_cfg.get("keep_files", 5))
    fh = RotatingFileHandler(log_path, maxBytes=rotate_bytes, backupCount=keep_files, encoding="utf-8")
    formatter = logging.Formatter("%(asctime)s %(levelname)s %(message)s")
    fh.setFormatter(formatter)
    logger.addHandler(fh)

    sh = logging.StreamHandler()
    sh.setFormatter(formatter)
    logger.addHandler(sh)
    return logger


def log_event(logger: logging.Logger, event_type: str, **kwargs: object) -> None:
    payload = {"event": event_type, **kwargs}
    logger.info(json.dumps(payload, ensure_ascii=True))


def ensure_metrics_csv(cfg: dict) -> Path:
    csv_path = Path(cfg.get("logging", {}).get("metrics_csv", "./logs/metrics.csv"))
    csv_path.parent.mkdir(parents=True, exist_ok=True)
    if not csv_path.exists():
        with csv_path.open("w", newline="", encoding="utf-8") as f:
            writer = csv.writer(f)
            writer.writerow(CSV_HEADER)
        return csv_path

    needs_recreate = False
    with csv_path.open("r", newline="", encoding="utf-8") as f:
        reader = csv.reader(f)
        header = next(reader, None)
        if header != CSV_HEADER:
            needs_recreate = True

    if needs_recreate:
        with csv_path.open("w", newline="", encoding="utf-8") as f:
            writer = csv.writer(f)
            writer.writerow(CSV_HEADER)
    return csv_path


def append_metrics(csv_path: Path, samples: list[ProcessSample]) -> None:
    if not samples:
        return
    with csv_path.open("a", newline="", encoding="utf-8") as f:
        writer = csv.writer(f)
        for s in samples:
            writer.writerow(
                [
                    s.timestamp.isoformat(timespec="seconds"),
                    s.pid,
                    s.name,
                    f"{s.cpu_percent:.2f}",
                    f"{s.rss_mb:.2f}",
                    f"{s.disk_read_mb_s:.4f}",
                    f"{s.disk_write_mb_s:.4f}",
                    s.thread_count,
                    f"{s.cpu_norm:.4f}",
                    f"{s.memory_norm:.4f}",
                    f"{s.disk_read_norm:.4f}",
                    f"{s.disk_write_norm:.4f}",
                    f"{s.thread_norm:.4f}",
                    f"{s.power_score:.4f}",
                    int(bool(s.is_high_power)),
                    s.exe,
                    s.username,
                    s.create_time,
                ]
            )
