#!/usr/bin/env python3
# ScreenCast portal client for t-xdph.sh: CreateSession, SelectSources, Start (the picker is a script),
# then one raw RGB frame from the PipeWire stream into argv[2]. argv[1]: 1 monitor, 2 window.
import subprocess, sys
import gi
gi.require_version('Gio', '2.0')
from gi.repository import Gio, GLib

types, out = int(sys.argv[1]), sys.argv[2]
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
loop = GLib.MainLoop()
sender = bus.get_unique_name()[1:].replace('.', '_')
n = [0]


def call(method, args):
    n[0] += 1
    tok = f"t{n[0]}"
    path = f"/org/freedesktop/portal/desktop/request/{sender}/{tok}"
    res = {}

    def on(_c, _s, _o, _i, _sig, p, *_a):
        res['r'] = p.unpack()
        loop.quit()

    sid = bus.signal_subscribe(None, 'org.freedesktop.portal.Request', 'Response', path, None, 0, on)
    args[-1]['handle_token'] = GLib.Variant('s', tok)
    sig = {'CreateSession': '(a{sv})', 'SelectSources': '(oa{sv})', 'Start': '(osa{sv})'}[method]
    bus.call_sync('org.freedesktop.portal.Desktop', '/org/freedesktop/portal/desktop',
                  'org.freedesktop.portal.ScreenCast', method, GLib.Variant(sig, tuple(args)), None, 0, -1, None)
    t = GLib.timeout_add_seconds(15, loop.quit)
    loop.run()
    GLib.source_remove(t) if 'r' in res else None
    bus.signal_unsubscribe(sid)
    r = res.get('r')
    print(method, r[0] if r else 'timeout', flush=True)
    return r


r = call('CreateSession', [{'session_handle_token': GLib.Variant('s', 's1')}])
sess = r[1]['session_handle']
call('SelectSources', [sess, {'types': GLib.Variant('u', types)}])
r = call('Start', [sess, '', {}])
if not r or r[0] != 0:
    sys.exit(1)
st = r[1]['streams'][0]
ser, (w, h) = st[1]['pipewire-serial'], st[1]['size']
print(f"stream {w}x{h}", flush=True)
props = f"props,target.object=(string){ser},media.type=Video,media.category=Capture"
cmd = ['timeout', '10', 'gst-launch-1.0', '-q', 'pipewiresrc', f'target-object={ser}', f'stream-properties={props}',
       'num-buffers=3', '!', 'videoconvert', '!', 'video/x-raw,format=RGB', '!', 'filesink', f'location={out}']
sys.exit(subprocess.run(cmd).returncode)
