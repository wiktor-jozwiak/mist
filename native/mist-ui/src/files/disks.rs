// USB sticks, SD cards and external disks through UDisks2: what can be mounted, mount, and safe removal.
// Mounted volumes are already in fs::drives() (/proc/self/mounts); this adds the unmounted ones and "eject".
// Event-driven: the watcher sleeps on UDisks2's signals.
use std::collections::HashMap;
use zbus::blocking::Connection;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

const DEST: &str = "org.freedesktop.UDisks2";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const FS: &str = "org.freedesktop.UDisks2.Filesystem";
const DRIVE: &str = "org.freedesktop.UDisks2.Drive";

type Props = HashMap<String, OwnedValue>;
type Objs = HashMap<OwnedObjectPath, HashMap<String, Props>>;

#[derive(Clone, Debug, PartialEq)]
pub struct Vol {
    pub obj: String,
    pub drive: String,
    pub name: String,
    pub size: u64,
    pub mount: Option<String>,
}

fn flag(p: &Props, k: &str) -> bool {
    p.get(k).and_then(|v| bool::try_from(v).ok()).unwrap_or(false)
}
fn text(p: &Props, k: &str) -> String {
    p.get(k).and_then(|v| <&str>::try_from(v).ok()).unwrap_or("").to_string()
}
// MountPoints is an array of NUL-terminated byte strings
fn mount_of(p: &Props) -> Option<String> {
    let v = p.get("MountPoints")?.try_clone().ok()?;
    let all = Vec::<Vec<u8>>::try_from(v).ok()?;
    let mut s = all.into_iter().next()?;
    s.retain(|&b| b != 0);
    Some(String::from_utf8_lossy(&s).into_owned())
}

// removable filesystems (not the system's own disks, nothing udev says to hide)
fn volumes(objs: &Objs) -> Vec<Vol> {
    let mut v: Vec<Vol> = objs
        .iter()
        .filter_map(|(path, ifs)| {
            let (b, f) = (ifs.get(BLOCK)?, ifs.get(FS)?);
            if flag(b, "HintSystem") || flag(b, "HintIgnore") {
                return None;
            }
            let drive = b.get("Drive").and_then(|v| v.downcast_ref::<zbus::zvariant::ObjectPath>().ok()).map(|p| p.to_string()).unwrap_or_default();
            let size = b.get("Size").and_then(|v| u64::try_from(v).ok()).unwrap_or(0);
            let mut name = text(b, "IdLabel");
            if name.is_empty() {
                let d = objs.iter().find(|o| o.0.as_str() == drive).and_then(|o| o.1.get(DRIVE));
                name = d.map(|d| format!("{} {}", text(d, "Vendor"), text(d, "Model")).trim().to_string()).unwrap_or_default();
            }
            if name.is_empty() {
                name = crate::files::fs::size(size);
            }
            Some(Vol { obj: path.to_string(), drive, name, size, mount: mount_of(f) })
        })
        .collect();
    v.sort_by(|a, b| a.obj.cmp(&b.obj));
    v
}

fn objects(c: &Connection) -> zbus::Result<Objs> {
    c.call_method(Some(DEST), "/org/freedesktop/UDisks2", Some("org.freedesktop.DBus.ObjectManager"), "GetManagedObjects", &())?.body().deserialize()
}

// calls `changed` with the list now and after every change of it; ends when the bus goes
pub fn watch(changed: impl Fn(Vec<Vol>) + Send + 'static) {
    let _ = std::thread::Builder::new().name("disks".into()).stack_size(256 * 1024).spawn(move || {
        let run = || -> zbus::Result<()> {
            let c = Connection::system()?;
            let rule = zbus::MatchRule::builder().msg_type(zbus::message::Type::Signal).sender(DEST)?.build();
            // subscribed before the first look, so a stick plugged in between is not missed
            let signals = zbus::blocking::MessageIterator::for_match_rule(rule, &c, Some(64))?;
            let mut last = volumes(&objects(&c).unwrap_or_default());
            changed(last.clone());
            for _ in signals {
                let now = volumes(&objects(&c).unwrap_or_default());
                if now != last {
                    changed(now.clone());
                    last = now;
                }
            }
            Ok(())
        };
        if let Err(e) = run() {
            eprintln!("disks: {e}");
        }
    });
}

fn why(e: zbus::Error) -> String {
    match e {
        zbus::Error::MethodError(_, Some(m), _) => m,
        e => e.to_string(),
    }
}
fn call(c: &Connection, obj: &str, iface: &str, method: &str) -> Result<zbus::Message, String> {
    let opts: HashMap<&str, Value> = HashMap::new();
    c.call_method(Some(DEST), obj, Some(iface), method, &opts).map_err(why)
}

// returns where it was mounted (blocks: call from a worker)
pub fn mount(obj: &str) -> Result<String, String> {
    let c = Connection::system().map_err(why)?;
    call(&c, obj, FS, "Mount")?.body().deserialize::<String>().map_err(why)
}

// unmount every volume of the drive, then stop it, so it can be pulled out (blocks)
pub fn eject(drive: &str, vols: &[Vol]) -> Result<(), String> {
    let c = Connection::system().map_err(why)?;
    for v in vols.iter().filter(|v| v.drive == drive && v.mount.is_some()) {
        call(&c, &v.obj, FS, "Unmount")?;
    }
    let objs = objects(&c).map_err(why)?;
    let Some(d) = objs.iter().find(|o| o.0.as_str() == drive).and_then(|o| o.1.get(DRIVE)) else { return Ok(()) };
    // the files are safe once unmounted: a drive that cannot be stopped is not an error
    if flag(d, "Ejectable") {
        let _ = call(&c, drive, DRIVE, "Eject");
    }
    if flag(d, "CanPowerOff") {
        let _ = call(&c, drive, DRIVE, "PowerOff");
    }
    Ok(())
}
