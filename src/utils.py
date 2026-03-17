from __future__ import annotations

from datetime import datetime


def now_iso() -> str:
    return datetime.now().isoformat(timespec="seconds")


def is_whitelisted(name: str, exe: str, cfg: dict) -> bool:
    filters = cfg.get("filters", {})
    wl_names = {n.lower() for n in filters.get("whitelist_process_names", [])}
    wl_paths = filters.get("whitelist_paths", [])

    if (name or "").lower() in wl_names:
        return True

    exe_l = (exe or "").lower()
    for prefix in wl_paths:
        if exe_l.startswith(prefix.lower()):
            return True
    return False


def is_system_process(name: str) -> bool:
    return (name or "").lower() in {"system", "registry", "idle"}
