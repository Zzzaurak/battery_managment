from __future__ import annotations

from collections import defaultdict

from .models import ProcessSample, RuleHit


def _safe_ratio(value: float, threshold: float) -> float:
    if threshold <= 0:
        return 0.0
    return max(0.0, min(value / threshold, 2.0))


class PowerScoreDetector:
    def __init__(self, cfg: dict) -> None:
        self.cfg = cfg
        monitor = cfg.get("monitor", {})
        rules = cfg.get("rules", {})
        scoring = rules.get("scoring", {})

        self.sustain_hits = int(monitor.get("sustain_hits", 3))
        self.score_threshold = float(monitor.get("score_threshold", 1.0))

        self.thresholds = {
            "cpu": float(scoring.get("thresholds", {}).get("cpu_percent", 20.0)),
            "memory": float(scoring.get("thresholds", {}).get("memory_mb", 800.0)),
            "disk_read": float(scoring.get("thresholds", {}).get("disk_read_mb_s", 8.0)),
            "disk_write": float(scoring.get("thresholds", {}).get("disk_write_mb_s", 8.0)),
            "threads": float(scoring.get("thresholds", {}).get("thread_count", 80.0)),
        }
        self.weights = {
            "cpu": float(scoring.get("weights", {}).get("cpu", 0.35)),
            "memory": float(scoring.get("weights", {}).get("memory", 0.2)),
            "disk_read": float(scoring.get("weights", {}).get("disk_read", 0.2)),
            "disk_write": float(scoring.get("weights", {}).get("disk_write", 0.15)),
            "threads": float(scoring.get("weights", {}).get("threads", 0.1)),
        }
        enabled = scoring.get("enabled_metrics", {})
        self.enabled = {
            "cpu": bool(enabled.get("cpu", True)),
            "memory": bool(enabled.get("memory", True)),
            "disk_read": bool(enabled.get("disk_read", True)),
            "disk_write": bool(enabled.get("disk_write", True)),
            "threads": bool(enabled.get("threads", True)),
        }

        self._hit_count: dict[int, int] = defaultdict(int)

    def _normalized_weights(self) -> dict[str, float]:
        active = {k: w for k, w in self.weights.items() if self.enabled.get(k, False)}
        total = sum(active.values())
        if total <= 0:
            return {k: 0.0 for k in self.weights}
        result = {k: 0.0 for k in self.weights}
        for k, v in active.items():
            result[k] = v / total
        return result

    def _score_sample(self, s: ProcessSample) -> float:
        w = self._normalized_weights()

        s.cpu_norm = _safe_ratio(s.cpu_percent, self.thresholds["cpu"]) if self.enabled["cpu"] else 0.0
        s.memory_norm = _safe_ratio(s.rss_mb, self.thresholds["memory"]) if self.enabled["memory"] else 0.0
        s.disk_read_norm = (
            _safe_ratio(s.disk_read_mb_s, self.thresholds["disk_read"]) if self.enabled["disk_read"] else 0.0
        )
        s.disk_write_norm = (
            _safe_ratio(s.disk_write_mb_s, self.thresholds["disk_write"]) if self.enabled["disk_write"] else 0.0
        )
        s.thread_norm = _safe_ratio(float(s.thread_count), self.thresholds["threads"]) if self.enabled["threads"] else 0.0

        s.power_score = (
            s.cpu_norm * w["cpu"]
            + s.memory_norm * w["memory"]
            + s.disk_read_norm * w["disk_read"]
            + s.disk_write_norm * w["disk_write"]
            + s.thread_norm * w["threads"]
        )
        s.is_high_power = s.power_score >= self.score_threshold
        return s.power_score

    def evaluate(self, samples: list[ProcessSample]) -> list[RuleHit]:
        current_pids = {s.pid for s in samples}
        for pid in list(self._hit_count.keys()):
            if pid not in current_pids:
                self._hit_count.pop(pid, None)

        hits: list[RuleHit] = []
        for s in samples:
            score = self._score_sample(s)
            if score >= self.score_threshold:
                self._hit_count[s.pid] += 1
            else:
                self._hit_count[s.pid] = 0

            if self._hit_count[s.pid] >= self.sustain_hits:
                hits.append(
                    RuleHit(
                        pid=s.pid,
                        name=s.name,
                        reason="power_score",
                        cpu_percent=s.cpu_percent,
                        rss_mb=s.rss_mb,
                        power_score=s.power_score,
                    )
                )
        return hits
