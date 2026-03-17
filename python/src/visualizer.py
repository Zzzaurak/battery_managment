from __future__ import annotations

from collections import defaultdict
from pathlib import Path

import matplotlib.pyplot as plt

from .models import ProcessSample


def _sum_contrib(s: ProcessSample, poll_interval_sec: float) -> dict[str, float]:
    return {
        "cpu": s.cpu_norm * poll_interval_sec,
        "memory": s.memory_norm * poll_interval_sec,
        "disk_read": s.disk_read_norm * poll_interval_sec,
        "disk_write": s.disk_write_norm * poll_interval_sec,
        "threads": s.thread_norm * poll_interval_sec,
    }


def build_ranked_scores(samples: list[ProcessSample], poll_interval_sec: float) -> dict[str, dict[str, float]]:
    totals: dict[str, dict[str, float]] = defaultdict(
        lambda: {"total": 0.0, "cpu": 0.0, "memory": 0.0, "disk_read": 0.0, "disk_write": 0.0, "threads": 0.0}
    )
    for s in samples:
        if not s.is_high_power:
            continue
        key = f"{s.name} (pid={s.pid})"
        contrib = _sum_contrib(s, poll_interval_sec)
        totals[key]["cpu"] += contrib["cpu"]
        totals[key]["memory"] += contrib["memory"]
        totals[key]["disk_read"] += contrib["disk_read"]
        totals[key]["disk_write"] += contrib["disk_write"]
        totals[key]["threads"] += contrib["threads"]
        totals[key]["total"] += s.power_score * poll_interval_sec
    return totals


def save_visualizations(samples: list[ProcessSample], cfg: dict, poll_interval_sec: float) -> list[Path]:
    viz_cfg = cfg.get("visualization", {})
    top_n = int(viz_cfg.get("top_n", 10))
    min_score = float(viz_cfg.get("min_energy_score", 0.1))
    output_dir = Path(viz_cfg.get("output_dir", "./logs"))
    output_dir.mkdir(parents=True, exist_ok=True)

    totals = build_ranked_scores(samples, poll_interval_sec)
    ranked = sorted(totals.items(), key=lambda kv: kv[1]["total"], reverse=True)
    rows = [(k, v) for k, v in ranked[:top_n] if v["total"] >= min_score]
    if not rows:
        return []

    labels = [k for k, _ in rows]
    scores = [v["total"] for _, v in rows]

    out_files: list[Path] = []

    fig1 = plt.figure(figsize=(12, 6))
    plt.barh(labels[::-1], scores[::-1], color="#2a9d8f")
    plt.xlabel("Accumulated Power Score")
    plt.ylabel("Process")
    plt.title("Top High-Power Processes")
    plt.tight_layout()
    path1 = output_dir / "high_power_processes_top.png"
    fig1.savefig(path1, dpi=150)
    plt.close(fig1)
    out_files.append(path1)

    cpu_vals = [v["cpu"] for _, v in rows]
    mem_vals = [v["memory"] for _, v in rows]
    read_vals = [v["disk_read"] for _, v in rows]
    write_vals = [v["disk_write"] for _, v in rows]
    thread_vals = [v["threads"] for _, v in rows]

    fig2 = plt.figure(figsize=(12, 7))
    y = range(len(labels))
    left_cpu = [0.0] * len(labels)
    plt.barh(y, cpu_vals, left=left_cpu, label="CPU")

    left_mem = [left_cpu[i] + cpu_vals[i] for i in range(len(labels))]
    plt.barh(y, mem_vals, left=left_mem, label="Memory")

    left_read = [left_mem[i] + mem_vals[i] for i in range(len(labels))]
    plt.barh(y, read_vals, left=left_read, label="Disk Read")

    left_write = [left_read[i] + read_vals[i] for i in range(len(labels))]
    plt.barh(y, write_vals, left=left_write, label="Disk Write")

    left_thread = [left_write[i] + write_vals[i] for i in range(len(labels))]
    plt.barh(y, thread_vals, left=left_thread, label="Threads")

    plt.yticks(list(y), labels)
    plt.xlabel("Accumulated Normalized Contribution")
    plt.ylabel("Process")
    plt.title("High-Power Score Breakdown by Process")
    plt.legend(loc="best")
    plt.gca().invert_yaxis()
    plt.tight_layout()
    path2 = output_dir / "high_power_processes_breakdown.png"
    fig2.savefig(path2, dpi=150)
    plt.close(fig2)
    out_files.append(path2)

    return out_files
