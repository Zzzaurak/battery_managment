from __future__ import annotations

import time

import psutil

from .loggerx import log_event
from .models import RuleHit
from .utils import is_system_process, is_whitelisted


class Enforcer:
    def __init__(self, cfg: dict, logger) -> None:
        self.cfg = cfg
        self.logger = logger
        self.mode = str(cfg.get("app", {}).get("mode", "dry-run"))
        self.enable_kill = bool(cfg.get("actions", {}).get("on_battery", {}).get("enable_kill", False))
        self.graceful_timeout = int(cfg.get("actions", {}).get("on_battery", {}).get("graceful_timeout_sec", 8))
        self.force_kill = bool(cfg.get("actions", {}).get("on_battery", {}).get("force_kill", True))
        self.cooldown_sec = int(cfg.get("monitor", {}).get("cooldown_sec", 120))
        self.min_uptime_sec = int(cfg.get("actions", {}).get("safety", {}).get("min_uptime_sec", 30))
        self.never_kill_system = bool(
            cfg.get("actions", {}).get("safety", {}).get("never_kill_system_processes", True)
        )
        self._last_action_by_pid: dict[int, float] = {}

    def _in_cooldown(self, pid: int) -> bool:
        last = self._last_action_by_pid.get(pid)
        if last is None:
            return False
        return (time.time() - last) < self.cooldown_sec

    def _mark_action(self, pid: int) -> None:
        self._last_action_by_pid[pid] = time.time()

    def apply(self, hits: list[RuleHit]) -> None:
        for hit in hits:
            try:
                proc = psutil.Process(hit.pid)
                name = proc.name()
                exe = proc.exe() if proc.exe() else ""

                if self._in_cooldown(hit.pid):
                    log_event(self.logger, "skipped_cooldown", pid=hit.pid, name=name)
                    continue

                if is_whitelisted(name, exe, self.cfg):
                    log_event(self.logger, "skipped_whitelist", pid=hit.pid, name=name)
                    continue

                if self.never_kill_system and is_system_process(name):
                    log_event(self.logger, "skipped_system", pid=hit.pid, name=name)
                    continue

                uptime = time.time() - proc.create_time()
                if uptime < self.min_uptime_sec:
                    log_event(self.logger, "skipped_min_uptime", pid=hit.pid, name=name, uptime_sec=round(uptime, 2))
                    continue

                if self.mode == "dry-run" or not self.enable_kill:
                    log_event(
                        self.logger,
                        "would_terminate",
                        pid=hit.pid,
                        name=name,
                        reason=hit.reason,
                        cpu_percent=round(hit.cpu_percent, 2),
                        rss_mb=round(hit.rss_mb, 2),
                        power_score=round(hit.power_score, 4),
                    )
                    self._mark_action(hit.pid)
                    continue

                proc.terminate()
                gone, alive = psutil.wait_procs([proc], timeout=self.graceful_timeout)
                if alive and self.force_kill:
                    for p in alive:
                        p.kill()
                    log_event(
                        self.logger,
                        "killed",
                        pid=hit.pid,
                        name=name,
                        reason=hit.reason,
                        power_score=round(hit.power_score, 4),
                    )
                else:
                    log_event(
                        self.logger,
                        "terminated",
                        pid=hit.pid,
                        name=name,
                        reason=hit.reason,
                        power_score=round(hit.power_score, 4),
                    )
                self._mark_action(hit.pid)
            except (psutil.NoSuchProcess, psutil.ZombieProcess):
                log_event(self.logger, "process_disappeared", pid=hit.pid, name=hit.name)
            except psutil.AccessDenied:
                log_event(self.logger, "access_denied", pid=hit.pid, name=hit.name)
            except Exception as exc:
                log_event(self.logger, "enforce_error", pid=hit.pid, name=hit.name, error=str(exc))
