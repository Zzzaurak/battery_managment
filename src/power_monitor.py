from __future__ import annotations

import psutil


def get_on_battery() -> bool:
    battery = psutil.sensors_battery()
    if battery is None:
        return False
    return not bool(battery.power_plugged)


class PowerStateTracker:
    def __init__(self) -> None:
        self._last_on_battery = get_on_battery()

    def poll_transition(self) -> tuple[bool, bool]:
        current = get_on_battery()
        changed = current != self._last_on_battery
        old = self._last_on_battery
        self._last_on_battery = current
        return changed, old
