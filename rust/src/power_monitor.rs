use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

pub fn on_battery() -> bool {
    unsafe {
        let mut status = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut status).is_ok() {
            return status.ACLineStatus == 0;
        }
    }
    false
}

pub struct PowerStateTracker {
    last_on_battery: bool,
}

impl PowerStateTracker {
    pub fn new() -> Self {
        Self {
            last_on_battery: on_battery(),
        }
    }

    pub fn poll_transition(&mut self) -> Option<(bool, bool)> {
        let current = on_battery();
        if current != self.last_on_battery {
            let old = self.last_on_battery;
            self.last_on_battery = current;
            return Some((old, current));
        }
        None
    }
}
