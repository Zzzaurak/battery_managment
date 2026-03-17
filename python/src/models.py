from dataclasses import dataclass
from datetime import datetime


@dataclass
class ProcessSample:
    timestamp: datetime
    pid: int
    name: str
    cpu_percent: float
    rss_mb: float
    disk_read_mb_s: float
    disk_write_mb_s: float
    thread_count: int
    exe: str
    username: str
    create_time: float
    power_score: float = 0.0
    cpu_norm: float = 0.0
    memory_norm: float = 0.0
    disk_read_norm: float = 0.0
    disk_write_norm: float = 0.0
    thread_norm: float = 0.0
    is_high_power: bool = False


@dataclass
class RuleHit:
    pid: int
    name: str
    reason: str
    cpu_percent: float
    rss_mb: float
    power_score: float


@dataclass
class EventRecord:
    timestamp: datetime
    event_type: str
    details: str
