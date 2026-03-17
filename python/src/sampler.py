from __future__ import annotations

import time
from datetime import datetime

import psutil

from .models import ProcessSample


class ProcessSampler:
    def __init__(self) -> None:
        self._last_seen_ts = time.time()
        self._last_io_by_pid: dict[int, tuple[int, int, float]] = {}

    def warmup_cpu(self) -> None:
        for proc in psutil.process_iter(attrs=["pid"]):
            try:
                proc.cpu_percent(interval=None)
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                continue

    def sample_processes(self) -> list[ProcessSample]:
        now_dt = datetime.now()
        now_ts = time.time()
        elapsed = max(now_ts - self._last_seen_ts, 1e-6)
        self._last_seen_ts = now_ts

        samples: list[ProcessSample] = []
        current_pids: set[int] = set()

        for proc in psutil.process_iter(attrs=["pid", "name", "exe", "username", "create_time", "num_threads"]):
            try:
                info = proc.info
                pid = int(info.get("pid", 0))
                current_pids.add(pid)

                cpu = float(proc.cpu_percent(interval=None))
                mem = float(proc.memory_info().rss / 1024 / 1024)

                io = proc.io_counters()
                read_bytes = int(getattr(io, "read_bytes", 0))
                write_bytes = int(getattr(io, "write_bytes", 0))

                prev = self._last_io_by_pid.get(pid)
                if prev is None:
                    disk_read_mb_s = 0.0
                    disk_write_mb_s = 0.0
                else:
                    prev_read, prev_write, prev_ts = prev
                    dt = max(now_ts - prev_ts, 1e-6)
                    disk_read_mb_s = max(0.0, (read_bytes - prev_read) / 1024 / 1024 / dt)
                    disk_write_mb_s = max(0.0, (write_bytes - prev_write) / 1024 / 1024 / dt)

                self._last_io_by_pid[pid] = (read_bytes, write_bytes, now_ts)

                samples.append(
                    ProcessSample(
                        timestamp=now_dt,
                        pid=pid,
                        name=str(info.get("name") or ""),
                        cpu_percent=cpu,
                        rss_mb=mem,
                        disk_read_mb_s=disk_read_mb_s,
                        disk_write_mb_s=disk_write_mb_s,
                        thread_count=int(info.get("num_threads") or 0),
                        exe=str(info.get("exe") or ""),
                        username=str(info.get("username") or ""),
                        create_time=float(info.get("create_time") or 0.0),
                    )
                )
            except (
                psutil.NoSuchProcess,
                psutil.AccessDenied,
                psutil.ZombieProcess,
                psutil.Error,
                OSError,
            ):
                continue

        for pid in list(self._last_io_by_pid.keys()):
            if pid not in current_pids:
                self._last_io_by_pid.pop(pid, None)

        return samples
