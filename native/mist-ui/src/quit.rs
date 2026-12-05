// Dock "Zakończ aplikację" / "Wymuś zamknięcie" (macOS Quit / Force Quit).
// Quit: the app's windows get a close request first (the app can still ask to save); after GRACE the
// processes that are still running and have no window left (tray apps: Discord, Steam, Telegram) get
// SIGTERM. A process that still shows a window by then (a "save changes?" dialog) is left alone.
// Force quit: SIGKILL at once. Only the window's own pid, never its process group: a terminal started from
// the app lives on. Each pid is checked before the signal: ours (same uid), not the shell itself, not the
// compositor or Xwayland, and still the same process (start time from /proc/<pid>/stat, so a pid reused
// during the grace period is not hit).
use std::time::Duration;

pub const GRACE: Duration = Duration::from_secs(3);
const NEVER: [&str; 3] = ["mist-comp", "Xwayland", "systemd"];

#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    pub pid: i32,
    start: u64,
}

// field 22 of /proc/<pid>/stat; the comm (field 2) can hold spaces and ')' so parse after the last ')'
fn start_time(stat: &str) -> Option<u64> {
    let rest = &stat[stat.rfind(')')? + 1..];
    rest.split_whitespace().nth(19)?.parse().ok()
}

fn real_uid(status: &str) -> Option<u32> {
    status.lines().find_map(|l| l.strip_prefix("Uid:")).and_then(|v| v.split_whitespace().next()?.parse().ok())
}

// the pids of these windows that may be signalled, each once
pub fn targets(pids: impl IntoIterator<Item = i32>) -> Vec<Target> {
    let me = std::process::id() as i32;
    let parent = unsafe { libc::getppid() };
    let uid = unsafe { libc::getuid() };
    let mut out: Vec<Target> = Vec::new();
    for pid in pids {
        if pid <= 1 || pid == me || pid == parent || out.iter().any(|t| t.pid == pid) {
            continue;
        }
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else { continue };
        let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
        if NEVER.contains(&comm.trim()) {
            continue;
        }
        let owner = std::fs::read_to_string(format!("/proc/{pid}/status")).ok().and_then(|s| real_uid(&s));
        if owner != Some(uid) {
            continue;
        }
        if let Some(start) = start_time(&stat) {
            out.push(Target { pid, start });
        }
    }
    out
}

fn same(t: &Target) -> bool {
    std::fs::read_to_string(format!("/proc/{}/stat", t.pid)).ok().and_then(|s| start_time(&s)) == Some(t.start)
}

fn signal(t: &Target, sig: i32) -> bool {
    same(t) && unsafe { libc::kill(t.pid, sig) } == 0
}

pub fn force(ts: &[Target]) -> usize {
    ts.iter().filter(|t| signal(t, libc::SIGKILL)).count()
}

// after the windows were asked to close: wait, then end what kept running without a window
pub fn after_close(ts: Vec<Target>) {
    if ts.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(GRACE);
        let with_window: Vec<i32> = crate::sys::hypr_request("j/clients")
            .and_then(|v| v.as_array().map(|a| a.iter().filter_map(|c| c["pid"].as_i64()).map(|p| p as i32).collect()))
            .unwrap_or_default();
        for t in ts.iter().filter(|t| !with_window.contains(&t.pid)) {
            if signal(t, libc::SIGTERM) {
                eprintln!("mist: quit: SIGTERM {}", t.pid);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stat_start_time() {
        // comm with spaces and a ')' inside
        let s = "1234 (a) b (c)) S 1 1234 1234 0 -1 4194560 100 0 0 0 5 3 0 0 20 0 1 0 987654 1000 10 18446744073709551615";
        assert_eq!(start_time(s), Some(987654));
        assert_eq!(start_time("garbage"), None);
    }

    #[test]
    fn uid_line() {
        assert_eq!(real_uid("Name:\tx\nUid:\t1000\t1000\t1000\t1000\n"), Some(1000));
        assert_eq!(real_uid("Name:\tx\n"), None);
    }

    #[test]
    fn guards() {
        let me = std::process::id() as i32;
        // never ourselves, init, the parent, unknown pids; a live child of ours is fine, once
        let mut c = std::process::Command::new("sleep").arg("30").spawn().unwrap();
        let child = c.id() as i32;
        let t = targets([-1, 0, 1, me, unsafe { libc::getppid() }, 999_999_999, child, child]);
        assert_eq!(t.iter().map(|t| t.pid).collect::<Vec<_>>(), vec![child]);
        assert_eq!(force(&t), 1);
        let st = c.wait().unwrap();
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(st.signal(), Some(libc::SIGKILL));
        // a reused pid (start time differs) is not signalled
        let stale = Target { pid: me, start: 1 };
        assert!(!signal(&stale, 0));
    }
}
