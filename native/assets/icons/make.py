#!/usr/bin/env python3
"""The app icons of Mist's own apps (Files, Player, Settings), written as SVG.
   native/assets/icons/make.py            -> hicolor/scalable/apps/mist-*.svg next to this file
One family: the macOS icon grid (a squircle of 824 px on a 1024 canvas, a soft shadow under it), one navy tile,
one blue material in two layers and one warm accent. No text and no filters beyond a drop shadow, so the files
render the same in resvg (the dock's tiles), librsvg and Qt."""
import math
from pathlib import Path

OUT = Path(__file__).parent / "hicolor/scalable/apps"


def squircle(c=512.0, r=412.0, n=5.0, steps=192):
    # superellipse |x|^n + |y|^n = r^n: the iOS / macOS tile outline
    pts = []
    for i in range(steps):
        t = 2 * math.pi * i / steps
        x, y = math.cos(t), math.sin(t)
        pts.append(f"{c + r * math.copysign(abs(x) ** (2 / n), x):.1f},{c + r * math.copysign(abs(y) ** (2 / n), y):.1f}")
    return "M" + " L".join(pts) + " Z"


TILE = squircle()


def stops(colours):
    return "".join(f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>' for o, c, a in colours)


def lin(name, colours, x2=0, y2=1):
    return f'<linearGradient id="{name}" x1="0" y1="0" x2="{x2}" y2="{y2}">{stops(colours)}</linearGradient>'


def rad(name, cx, cy, r, colours):
    return f'<radialGradient id="{name}" cx="{cx}" cy="{cy}" r="{r}">{stops(colours)}</radialGradient>'


def shadow(name, box, dy, blur, colour, opacity):
    x, w, h = box
    return (f'<filter id="{name}" x="{x}" y="{x}" width="{w}" height="{h}">'
            f'<feDropShadow dx="0" dy="{dy}" stdDeviation="{blur}" flood-color="{colour}" flood-opacity="{opacity}"/></filter>')


DEFS = "\n    ".join([
    lin("bg", [(0, "#3b5a9e", 1), (0.5, "#1f2f63", 1), (1, "#0c1232", 1)], 0.3, 1),
    lin("sheen", [(0, "#ffffff", 0.20), (1, "#ffffff", 0)]),
    lin("rim", [(0, "#ffffff", 0.62), (0.35, "#ffffff", 0.08), (0.75, "#ffffff", 0.04), (1, "#ffffff", 0.28)]),
    lin("back", [(0, "#7fc4ff", 1), (1, "#2a6cd0", 1)]),
    lin("front", [(0, "#cdeaff", 1), (0.18, "#94d2ff", 1), (1, "#2f7fee", 1)]),
    lin("warm", [(0, "#ffd08a", 1), (1, "#f0713c", 1)], 0.6, 1),
    lin("paper", [(0, "#ffffff", 1), (1, "#dbe6f6", 1)]),
    rad("glow", 0.5, 0.92, 0.7, [(0, "#6fb6ff", 0.45), (1, "#6fb6ff", 0)]),
    shadow("drop", ("-10%", "120%", "128%"), 18, 18, "#000000", 0.34),
    shadow("lift", ("-30%", "160%", "175%"), 28, 28, "#050310", 0.48),
    shadow("near", ("-20%", "140%", "150%"), 9, 10, "#050310", 0.35),
    f'<clipPath id="tile"><path d="{TILE}"/></clipPath>',
])


def frame(name, body):
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
  <title>{name}</title>
  <defs>
    {DEFS}
  </defs>
  <path d="{TILE}" fill="url(#bg)" filter="url(#drop)"/>
  <g clip-path="url(#tile)">
    <rect x="100" y="100" width="824" height="824" fill="url(#glow)"/>
{body}
    <path d="M100,100 H924 V400 Q512,300 100,400 Z" fill="url(#sheen)"/>
  </g>
  <path d="{TILE}" fill="none" stroke="url(#rim)" stroke-width="7"/>
</svg>
"""


def files():
    # a folder: the back with its tab, a sheet of paper, the lit front with a warm label
    body = """    <g transform="translate(512 520) scale(1.09) translate(-512 -515)">
      <g filter="url(#lift)">
        <path d="M222,306 Q222,262 266,262 H418 Q446,262 466,282 L502,318 H758 Q802,318 802,362 V690 H222 Z" fill="url(#back)"/>
        <path d="M224,304 Q228,265 266,265 H418 Q444,265 464,284 L501,321 H758 Q796,322 800,356" fill="none" stroke="#fff" stroke-opacity="0.55" stroke-width="5" stroke-linecap="round"/>
        <g filter="url(#near)"><g transform="rotate(-4 512 492)">
          <rect x="292" y="346" width="440" height="290" rx="22" fill="url(#paper)"/>
          <rect x="340" y="388" width="220" height="18" rx="9" fill="#9bb6dc"/>
        </g></g>
        <g filter="url(#near)"><path d="M204,458 Q202,420 242,420 H782 Q822,420 820,458 L800,730 Q797,768 758,768 H266 Q227,768 224,730 Z" fill="url(#front)"/></g>
        <path d="M240,424 H784" stroke="#fff" stroke-opacity="0.9" stroke-width="6" stroke-linecap="round"/>
        <rect x="430" y="566" width="164" height="34" rx="17" fill="url(#warm)"/>
      </g>
    </g>"""
    return frame("Mist Files", body)


def triangle(x, y, w, h, fill, round_, extra=""):
    # a play triangle; the stroke of the same fill rounds its corners
    f = fill if fill.startswith("#") else f"url(#{fill})"
    return (f'<path d="M{x},{y} L{x + w},{y + h / 2} L{x},{y + h} Z" fill="{f}" stroke="{f}" '
            f'stroke-width="{round_}" stroke-linejoin="round"{extra}/>')


def player():
    # a play triangle in two layers, a navy core and a warm triangle in it
    body = f"""    <g filter="url(#lift)">
      {triangle(340, 250, 440, 524, "back", 90, ' transform="translate(-32 -24)" opacity="0.85"')}
      <g filter="url(#near)">{triangle(340, 250, 440, 524, "front", 90)}</g>
    </g>
    {triangle(398, 374, 238, 276, "#16234f", 44)}
    <g filter="url(#near)">{triangle(434, 438, 128, 148, "warm", 30)}</g>"""
    return frame("Mist Player", body)


def gear(cx, cy, r_out, r_in, teeth, tooth_w):
    # a gear outline: `teeth` flat-topped teeth between r_in and r_out
    pts = []
    for i in range(teeth):
        a, step = 2 * math.pi * i / teeth, 2 * math.pi / teeth
        half = step * tooth_w / 2
        for off, r in ((-half * 1.35, r_in), (-half, r_out), (half, r_out), (half * 1.35, r_in)):
            pts.append(f"{cx + r * math.cos(a + off):.1f},{cy + r * math.sin(a + off):.1f}")
    return "M" + " L".join(pts) + " Z"


def settings():
    # a gear in two layers, a navy hub and a warm ring
    g = gear(524, 520, 292, 206, 8, 0.40)
    body = f"""    <g filter="url(#lift)">
      <path d="{g}" fill="url(#back)" stroke="url(#back)" stroke-width="44" stroke-linejoin="round" transform="translate(-30 -22)" opacity="0.85"/>
      <g filter="url(#near)"><path d="{g}" fill="url(#front)" stroke="url(#front)" stroke-width="44" stroke-linejoin="round"/></g>
    </g>
    <circle cx="524" cy="520" r="146" fill="#16234f"/>
    <circle cx="524" cy="520" r="146" fill="none" stroke="#0a1030" stroke-opacity="0.5" stroke-width="8"/>
    <g filter="url(#near)"><circle cx="524" cy="520" r="90" fill="none" stroke="url(#warm)" stroke-width="38"/></g>
    <circle cx="524" cy="520" r="36" fill="#fff"/>"""
    return frame("Mist Settings", body)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, f in (("mist-files", files), ("mist-player", player), ("mist-settings", settings)):
        (OUT / f"{name}.svg").write_text(f(), encoding="utf-8")
        print(OUT / f"{name}.svg")


main()
