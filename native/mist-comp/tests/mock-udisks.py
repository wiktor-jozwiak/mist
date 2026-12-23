#!/usr/bin/env python3
# a fake UDisks2 on a private bus (DBUS_SYSTEM_BUS_ADDRESS): one USB stick whose volume mounts at argv[1];
# every call is printed. An empty file argv[2] makes Unmount fail ("busy") while it exists.
import os, sys
from gi.repository import Gio, GLib

bus = Gio.bus_get_sync(Gio.BusType.SYSTEM)
MNT, BUSY = sys.argv[1], sys.argv[2]
P = "org.freedesktop.UDisks2"
ROOT = "/org/freedesktop/UDisks2"
VOL, SYS, DRV = ROOT + "/block_devices/sdz1", ROOT + "/block_devices/sda1", ROOT + "/drives/stick"
mounted = False
XML = f"""<node>
<interface name="org.freedesktop.DBus.ObjectManager"><method name="GetManagedObjects"><arg type="a{{oa{{sa{{sv}}}}}}" direction="out"/></method></interface>
<interface name="{P}.Filesystem"><method name="Mount"><arg type="a{{sv}}" direction="in"/><arg type="s" direction="out"/></method>
<method name="Unmount"><arg type="a{{sv}}" direction="in"/></method></interface>
<interface name="{P}.Drive"><method name="Eject"><arg type="a{{sv}}" direction="in"/></method><method name="PowerOff"><arg type="a{{sv}}" direction="in"/></method></interface></node>"""
ifs = {i.name: i for i in Gio.DBusNodeInfo.new_for_xml(XML).interfaces}

def say(*a):
    print(*a, flush=True)

def block(label, system):
    return {"HintSystem": GLib.Variant("b", system), "HintIgnore": GLib.Variant("b", False), "IdLabel": GLib.Variant("s", label),
            "Size": GLib.Variant("t", 32000000000), "Drive": GLib.Variant("o", DRV)}

def objects():
    mp = [list(MNT.encode() + b"\0")] if mounted else []
    return {VOL: {P + ".Block": block("PENDRIVE", False), P + ".Filesystem": {"MountPoints": GLib.Variant("aay", mp)}},
            SYS: {P + ".Block": block("SYSTEM", True), P + ".Filesystem": {"MountPoints": GLib.Variant("aay", [])}},
            DRV: {P + ".Drive": {"Ejectable": GLib.Variant("b", True), "CanPowerOff": GLib.Variant("b", True)}}}

def method(c, sender, path, iface, name, args, inv):
    global mounted
    if name == "GetManagedObjects":
        return inv.return_value(GLib.Variant("(a{oa{sa{sv}}})", (objects(),)))
    say(name, path.rsplit("/", 1)[1])
    if name == "Unmount" and os.path.exists(BUSY):
        return inv.return_dbus_error(P + ".Error.DeviceBusy", "target is busy")
    if name in ("Mount", "Unmount"):
        mounted = name == "Mount"
        bus.emit_signal(None, path, "org.freedesktop.DBus.Properties", "PropertiesChanged", GLib.Variant("(sa{sv}as)", (P + ".Filesystem", {}, ["MountPoints"])))
    inv.return_value(GLib.Variant("(s)", (MNT,)) if name == "Mount" else None)

bus.register_object(ROOT, ifs["org.freedesktop.DBus.ObjectManager"], method, None, None)
bus.register_object(VOL, ifs[P + ".Filesystem"], method, None, None)
bus.register_object(DRV, ifs[P + ".Drive"], method, None, None)
Gio.bus_own_name_on_connection(bus, P, 0, lambda *a: say("ready"), None)
GLib.MainLoop().run()
