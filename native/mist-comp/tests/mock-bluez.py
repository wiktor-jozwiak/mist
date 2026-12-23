#!/usr/bin/env python3
# a fake BlueZ on a private bus (DBUS_SYSTEM_BUS_ADDRESS): takes the agent's registration, then makes one
# agent call per name written into the fifo argv[1] and prints what came back
import sys, threading
from gi.repository import Gio, GLib

bus = Gio.bus_get_sync(Gio.BusType.SYSTEM)
agent, paired = None, False
XML = """<node>
<interface name="org.bluez.AgentManager1"><method name="RegisterAgent"><arg type="o" direction="in"/><arg type="s" direction="in"/></method>
<method name="RequestDefaultAgent"><arg type="o" direction="in"/></method></interface>
<interface name="org.bluez.Device1"><property name="Alias" type="s" access="read"/><property name="Paired" type="b" access="read"/></interface></node>"""
ifs = {i.name: i for i in Gio.DBusNodeInfo.new_for_xml(XML).interfaces}

def say(*a):
    print(*a, flush=True)

def method(c, sender, path, iface, name, args, inv):
    global agent
    if name == "RegisterAgent":
        agent = (sender, args[0])
    say(name)
    inv.return_value(None)

def prop(c, sender, path, iface, name):
    return GLib.Variant("s", "Keychron K3") if name == "Alias" else GLib.Variant("b", paired)

bus.register_object("/org/bluez", ifs["org.bluez.AgentManager1"], method, None, None)
DEV = "/org/bluez/hci0/dev_AA"
bus.register_object(DEV, ifs["org.bluez.Device1"], None, prop, None)

def done(c, res, what):
    try:
        v = c.call_finish(res)
        say(what, "->", v.unpack() if v else ())
    except GLib.Error as e:
        say(what, "-> error", e.message)

def run(what):
    global paired
    if what == "Paired":
        paired = True
        return
    args = {"RequestConfirmation": GLib.Variant("(ou)", (DEV, 4217)), "DisplayPasskey": GLib.Variant("(ouq)", (DEV, 815302, 0)), "Cancel": None}
    paired = False
    bus.call(agent[0], agent[1], "org.bluez.Agent1", what, args.get(what, GLib.Variant("(o)", (DEV,))), None, 0, 60000, None, done, what)

def fifo():
    while True:
        for line in open(sys.argv[1]):
            GLib.idle_add(run, line.strip())

Gio.bus_own_name_on_connection(bus, "org.bluez", 0, None, None)
threading.Thread(target=fifo, daemon=True).start()
GLib.MainLoop().run()
