from datetime import datetime

from src.detector import PowerScoreDetector
from src.models import ProcessSample


def mk_sample(pid: int, cpu: float, mem: float = 100.0) -> ProcessSample:
    return ProcessSample(
        timestamp=datetime.now(),
        pid=pid,
        name="dummy.exe",
        cpu_percent=cpu,
        rss_mb=mem,
        disk_read_mb_s=0.0,
        disk_write_mb_s=0.0,
        thread_count=5,
        exe="C:\\dummy.exe",
        username="user",
        create_time=0.0,
    )


def test_sustained_hits_after_n_samples():
    cfg = {
        "monitor": {"sustain_hits": 3, "score_threshold": 1.0},
        "rules": {
            "scoring": {
                "enabled_metrics": {"cpu": True, "memory": False, "disk_read": False, "disk_write": False, "threads": False},
                "thresholds": {"cpu_percent": 20.0, "memory_mb": 800, "disk_read_mb_s": 8.0, "disk_write_mb_s": 8.0, "thread_count": 80},
                "weights": {"cpu": 1.0, "memory": 0.0, "disk_read": 0.0, "disk_write": 0.0, "threads": 0.0},
            }
        },
    }
    d = PowerScoreDetector(cfg)

    assert d.evaluate([mk_sample(1, 25.0)]) == []
    assert d.evaluate([mk_sample(1, 30.0)]) == []
    hits = d.evaluate([mk_sample(1, 40.0)])
    assert len(hits) == 1
    assert hits[0].pid == 1
