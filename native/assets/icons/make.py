#!/usr/bin/env python3
"""The app icons of Mist's own apps (Files, Player, Settings,
Photos, Documents, Markup, Calculator, Monitor, Notes,
Clock, Disk Usage, Recorder, Mirror), written as SVG.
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


def card(x, y, w, h, extra=""):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="34" fill="url(#paper)"{extra}/>'


def photos():
    # two prints: a blue one behind, a white one in front with a warm sun over two hills
    body = f"""    <g filter="url(#lift)">
      <rect x="236" y="262" width="500" height="420" rx="40" fill="url(#back)" transform="rotate(-9 486 472)"/>
      <g filter="url(#near)">{card(272, 312, 510, 430)}</g>
      <rect x="306" y="346" width="442" height="362" rx="18" fill="#16234f"/>
      <circle cx="640" cy="440" r="54" fill="url(#warm)"/>
      <path d="M306,690 L446,500 Q462,482 478,500 L620,690 Z" fill="url(#front)"/>
      <path d="M490,708 L612,564 Q628,548 644,564 L748,690 V692 Q746,708 730,708 Z" fill="url(#back)"/>
      <path d="M306,672 L320,660 H748 V690 Q746,708 730,708 H324 Q308,708 306,690 Z" fill="url(#front)"/>
    </g>"""
    return frame("Mist Photos", body)


def docs():
    # a sheet with a folded corner, lines of text and a warm bookmark
    lines = "".join(f'<rect x="362" y="{y}" width="{w}" height="30" rx="15" fill="#8ea9d4"/>' for y, w in ((430, 300), (496, 300), (562, 300), (628, 190)))
    body = f"""    <g filter="url(#lift)">
      <path d="M300,250 Q300,216 334,216 H606 L756,366 V760 Q756,794 722,794 H334 Q300,794 300,760 Z" fill="url(#back)" transform="translate(-40 -8)" opacity="0.85"/>
      <g filter="url(#near)"><path d="M296,268 Q296,234 330,234 H596 L750,388 V774 Q750,808 716,808 H330 Q296,808 296,774 Z" fill="url(#paper)"/></g>
      <path d="M596,234 L750,388 H630 Q596,388 596,354 Z" fill="url(#front)"/>
      <path d="M362,234 H446 V386 L404,350 L362,386 Z" fill="url(#warm)"/>
{lines}
    </g>"""
    return frame("Mist Documents", body)


def markup():
    # a print with a warm pencil across it and the line it draws
    body = f"""    <g filter="url(#lift)">
      <g filter="url(#near)">{card(232, 268, 470, 500)}</g>
      <rect x="268" y="304" width="398" height="428" rx="18" fill="#16234f"/>
      <path d="M308,650 C360,560 410,690 466,620 S540,590 560,640" fill="none" stroke="url(#front)" stroke-width="34" stroke-linecap="round"/>
      <g filter="url(#near)" transform="rotate(42 640 420)">
        <path d="M586,188 Q586,152 622,152 H658 Q694,152 694,188 V226 H586 Z" fill="url(#back)"/>
        <rect x="586" y="226" width="108" height="330" fill="url(#warm)"/>
        <path d="M586,556 H694 L652,660 Q640,682 628,660 Z" fill="url(#paper)"/>
        <path d="M620,636 H660 L646,668 Q640,678 634,668 Z" fill="#16234f"/>
      </g>
    </g>"""
    return frame("Mist Markup", body)


def calculator():
    # a display and nine keys, the last one warm
    keys = "".join(
        f'<rect x="{300 + c * 152}" y="{430 + r * 124}" width="120" height="96" rx="30" fill="url(#{"warm" if (r, c) == (2, 2) else "front" if c == 2 else "paper"})"/>'
        for r in range(3) for c in range(3))
    body = f"""    <g filter="url(#lift)">
      <rect x="248" y="200" width="528" height="622" rx="64" fill="url(#back)"/>
      <rect x="300" y="248" width="424" height="138" rx="32" fill="#16234f"/>
      <rect x="560" y="300" width="124" height="34" rx="17" fill="#fff"/>
      <g filter="url(#near)">{keys}</g>
    </g>"""
    return frame("Mist Calculator", body)


def monitor():
    # a screen with a pulse line, a warm point at its end
    body = """    <g filter="url(#lift)">
      <rect x="196" y="270" width="632" height="470" rx="56" fill="url(#back)" transform="translate(-22 -18)" opacity="0.85"/>
      <g filter="url(#near)"><rect x="208" y="286" width="632" height="470" rx="56" fill="url(#front)"/></g>
      <rect x="248" y="326" width="552" height="390" rx="28" fill="#16234f"/>
      <path d="M280,548 H372 L424,442 L500,640 L566,500 L606,548 H712" fill="none" stroke="#cdeaff" stroke-width="34" stroke-linecap="round" stroke-linejoin="round"/>
      <circle cx="730" cy="548" r="40" fill="url(#warm)"/>
    </g>"""
    return frame("Mist Monitor", body)


def notes():
    # a yellow pad on the blue sheet: binding rings and lines
    rings = "".join(f'<rect x="{x}" y="206" width="30" height="96" rx="15" fill="url(#paper)"/>' for x in (360, 448, 536, 624))
    lines = "".join(f'<rect x="352" y="{y}" width="{w}" height="30" rx="15" fill="#8ea9d4"/>' for y, w in ((452, 320), (530, 320), (608, 320), (686, 200)))
    body = f"""    <g filter="url(#lift)">
      <rect x="284" y="250" width="490" height="560" rx="44" fill="url(#back)" transform="rotate(5 530 530)"/>
      <g filter="url(#near)">{card(278, 250, 468, 558)}</g>
      <path d="M278,284 Q278,250 312,250 H712 Q746,250 746,284 V376 H278 Z" fill="url(#warm)"/>
      {rings}
      {lines}
    </g>"""
    return frame("Mist Notes", body)


def clock():
    body = """    <g filter="url(#lift)">
      <circle cx="490" cy="492" r="296" fill="url(#back)" opacity="0.85"/>
      <g filter="url(#near)"><circle cx="524" cy="520" r="296" fill="url(#front)"/></g>
      <circle cx="524" cy="520" r="228" fill="url(#paper)"/>
      <path d="M524,370 V520 L620,580" fill="none" stroke="#16234f" stroke-width="40" stroke-linecap="round" stroke-linejoin="round"/>
      <circle cx="524" cy="520" r="34" fill="url(#warm)"/>
    </g>"""
    return frame("Mist Clock", body)


def disk():
    # a ring of what is used, the warm slice the biggest part
    body = """    <g filter="url(#lift)">
      <circle cx="512" cy="512" r="232" fill="none" stroke="url(#back)" stroke-width="132"/>
      <g filter="url(#near)">
        <path d="M512,280 A232,232 0 1 1 280,512" fill="none" stroke="url(#front)" stroke-width="132"/>
        <path d="M280,512 A232,232 0 0 1 512,280" fill="none" stroke="url(#warm)" stroke-width="132" transform="translate(-22 -22)"/>
      </g>
      <circle cx="512" cy="512" r="70" fill="url(#paper)"/>
    </g>"""
    return frame("Mist Disk Usage", body)


def recorder():
    body = """    <g filter="url(#lift)">
      <path d="M300,470 Q300,682 512,682 Q724,682 724,470" fill="none" stroke="url(#back)" stroke-width="56" stroke-linecap="round"/>
      <rect x="484" y="682" width="56" height="104" fill="url(#back)"/>
      <rect x="380" y="772" width="264" height="52" rx="26" fill="url(#paper)"/>
      <g filter="url(#near)"><rect x="392" y="214" width="240" height="384" rx="120" fill="url(#front)"/></g>
      <path d="M430,334 H594 M430,404 H594 M430,474 H594" stroke="#16234f" stroke-width="28" stroke-linecap="round"/>
      <circle cx="724" cy="278" r="58" fill="url(#warm)"/>
    </g>"""
    return frame("Mist Recorder", body)


def mirror():
    # a camera lens with a glint
    body = """    <g filter="url(#lift)">
      <rect x="236" y="262" width="552" height="520" rx="150" fill="url(#back)" transform="translate(-20 -16)" opacity="0.85"/>
      <g filter="url(#near)"><rect x="248" y="278" width="552" height="520" rx="150" fill="url(#front)"/></g>
      <circle cx="524" cy="538" r="188" fill="url(#paper)"/>
      <circle cx="524" cy="538" r="146" fill="#16234f"/>
      <circle cx="524" cy="538" r="76" fill="url(#back)"/>
      <circle cx="576" cy="486" r="30" fill="#fff"/>
      <circle cx="716" cy="366" r="34" fill="url(#warm)"/>
    </g>"""
    return frame("Mist Mirror", body)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, f in (("mist-files", files), ("mist-player", player), ("mist-settings", settings), ("mist-photos", photos),
                    ("mist-docs", docs), ("mist-markup", markup), ("mist-calculator", calculator), ("mist-monitor", monitor),
                    ("mist-notes", notes), ("mist-clock", clock), ("mist-disk", disk), ("mist-recorder", recorder), ("mist-mirror", mirror)):
        (OUT / f"{name}.svg").write_text(f(), encoding="utf-8")
        print(OUT / f"{name}.svg")


main()
