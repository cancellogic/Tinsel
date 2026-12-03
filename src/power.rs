// power — is this machine running on its battery? (user, session 3: "Tinsel
// should drop to 30fps on a battery as a default that the laptop user can
// override in pulp settings")
//
// Windows says so through GetSystemPowerStatus: ACLineStatus is 0 when the
// mains is unplugged, 1 when plugged in, 255 when it can't tell. Only a plain
// 0 counts as on battery (a desktop with no battery reports 1; an unknown is
// treated as plugged in, the old behaviour). A Mac asks pmset, Linux reads
// sysfs (below). Anywhere else it's never on battery.

/// Seconds between asking (plugging in or pulling the cord takes effect within this).
pub const ASK_EVERY: f32 = 10.0;

#[cfg(windows)]
pub fn on_battery() -> bool {
    #[repr(C)]
    #[allow(non_snake_case)]
    struct SystemPowerStatus {
        ACLineStatus: u8,
        BatteryFlag: u8,
        BatteryLifePercent: u8,
        SystemStatusFlag: u8,
        BatteryLifeTime: u32,
        BatteryFullLifeTime: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
    }
    let mut s = SystemPowerStatus { ACLineStatus: 255, BatteryFlag: 0, BatteryLifePercent: 0, SystemStatusFlag: 0, BatteryLifeTime: 0, BatteryFullLifeTime: 0 };
    // SAFETY: GetSystemPowerStatus writes one SYSTEM_POWER_STATUS into the
    // correctly sized, aligned local it's given, and keeps no pointer to it.
    let ok = unsafe { GetSystemPowerStatus(&mut s) } != 0;
    ok && s.ACLineStatus == 0
}

// roadmap: a Mac (session 3) says so through `pmset -g batt`, whose first
// line names the source: "Now drawing from 'Battery Power'" or "'AC Power'".
// Running it takes a few milliseconds, too long for a frame, so a little
// thread asks every ASK_EVERY seconds and leaves the answer in an atomic;
// the first ask starts it (and reads as plugged in until it has answered).
#[cfg(target_os = "macos")]
pub fn on_battery() -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;
    static BATTERY: AtomicBool = AtomicBool::new(false);
    static ASKER: OnceLock<()> = OnceLock::new();
    ASKER.get_or_init(|| {
        let _ = std::thread::Builder::new().name("pmset".into()).spawn(|| loop {
            let on = std::process::Command::new("/usr/bin/pmset").args(["-g", "batt"]).output()
                .map(|o| drawing_from_battery(&String::from_utf8_lossy(&o.stdout))).unwrap_or(false);
            BATTERY.store(on, Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_secs_f32(ASK_EVERY));
        });
    });
    BATTERY.load(Ordering::Relaxed)
}

/// pmset's answer read: on battery only if it plainly says so.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn drawing_from_battery(pmset: &str) -> bool {
    pmset.lines().next().is_some_and(|l| l.contains("'Battery Power'"))
}

// roadmap: Linux (session 3) keeps it in sysfs: each power supply is a folder
// under /sys/class/power_supply with a `type` file; a "Mains" one's `online`
// reads 1 when plugged in. On battery when there is a mains supply and none
// of them is online (a desktop with no battery has a mains supply online, or
// none at all: plugged in). A few tiny file reads, every ASK_EVERY seconds.
#[cfg(target_os = "linux")]
pub fn on_battery() -> bool {
    let Ok(dir) = std::fs::read_dir("/sys/class/power_supply") else { return false };
    let read = |p: std::path::PathBuf| std::fs::read_to_string(p).unwrap_or_default();
    let mains: Vec<String> = dir.flatten().map(|d| d.path())
        .filter(|p| read(p.join("type")).trim() == "Mains")
        .map(|p| read(p.join("online"))).collect();
    unplugged(&mains)
}

/// Every mains supply's `online` reading: on battery only if there are some and none reads 1.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn unplugged(mains: &[String]) -> bool { !mains.is_empty() && mains.iter().all(|m| m.trim() != "1") }

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub fn on_battery() -> bool { false }

#[cfg(test)]
mod tests {
    #[test]
    fn pmset_is_read_plainly() {
        assert!(super::drawing_from_battery("Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t85%; discharging"));
        assert!(!super::drawing_from_battery("Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t100%; charged"));
        assert!(!super::drawing_from_battery(""), "no answer: plugged in, the old behaviour");
    }

    #[test]
    fn sysfs_is_read_plainly() {
        let v = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(super::unplugged(&v(&["0\n"])), "a laptop off its charger");
        assert!(!super::unplugged(&v(&["1\n"])), "on its charger");
        assert!(!super::unplugged(&v(&[])), "no mains supply listed: a desktop, plugged in");
        assert!(!super::unplugged(&v(&["0", "1"])), "any one online will do");
    }
}
