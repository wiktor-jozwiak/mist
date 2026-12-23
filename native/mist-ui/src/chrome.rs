// The window dress of the small apps: one flat sheet, the traffic lights, a segmented switch, a large heading,
// rows parted by hairlines and a round button for the main action.
use crate::appwin::{Cmd, Cx, WinId};
use crate::gfx::{Canvas, Rgba};
use crate::text::{Style, Text};

// the header strip: traffic lights and the segmented switch
pub const TOP: f32 = 52.0;
// the margin of the sheet
pub const PAD: f32 = 32.0;

pub fn bg() -> Rgba {
    Rgba::rgb8(23, 24, 31, 1.0)
}
/// Text on the accent.
pub fn ink() -> Rgba {
    Rgba::rgb8(16, 32, 31, 1.0)
}
pub fn fg() -> Rgba {
    Rgba::rgb8(244, 247, 251, 0.97)
}
pub fn fg2() -> Rgba {
    Rgba::rgb8(222, 230, 242, 0.86)
}
pub fn faint() -> Rgba {
    Rgba::rgb8(196, 208, 226, 0.6)
}
pub fn white(a: f32) -> Rgba {
    Rgba::rgb8(255, 255, 255, a)
}
/// Mist teal under the default, the chosen or theme accent otherwise.
pub fn acc() -> Rgba {
    let a = crate::theme::accent();
    if a == crate::theme::ACCENT {
        Rgba::rgb8(138, 214, 208, 1.0)
    } else {
        a
    }
}

/// The window: one flat sheet.
pub fn background(c: &mut Canvas) {
    let (w, h) = (c.w(), c.h());
    c.rrect(0.0, 0.0, w, h, 0.0, bg());
}

/// The sheet again inside `r`: clips what was scrolled or zoomed past an edge.
pub fn restore(c: &mut Canvas, r: [f32; 4]) {
    if r[2] > 0.0 && r[3] > 0.0 {
        c.rrect(r[0], r[1], r[2], r[3], 0.0, bg());
    }
}

const LIGHTS: (f32, f32) = (18.0, 17.0);

/// The traffic light under the pointer: 0 close, 1 minimise, 2 maximise.
pub fn light_at(p: (f32, f32)) -> Option<u8> {
    let (x, y) = (p.0 - LIGHTS.0 + 3.0, p.1 - LIGHTS.1 + 3.0);
    ((0.0..63.0).contains(&x) && (0.0..19.0).contains(&y)).then(|| (x / 21.0) as u8)
}

pub fn lights(c: &mut Canvas, t: &mut Text, ptr: (f32, f32)) {
    let cols = [Rgba::hex("#ff5f57"), Rgba::hex("#febc2e"), Rgba::hex("#28c840")];
    let any = light_at(ptr).is_some();
    for (k, name) in ["x", "minus", "plus"].iter().enumerate() {
        let x = LIGHTS.0 + k as f32 * 21.0;
        c.rrect(x, LIGHTS.1, 13.0, 13.0, 6.5, cols[k]);
        if any {
            c.icon(t, x + 6.5, LIGHTS.1 + 6.5, name, 9.0, Rgba::rgb8(60, 20, 10, 0.75));
        }
    }
}

/// Minimise and maximise; closing is the app's own business.
pub fn light_cmd(k: u8, id: WinId, cx: &mut Cx) {
    cx.cmds.push(if k == 1 { Cmd::Minimize(id) } else { Cmd::Maximize(id) });
}

/// The line between two rows.
pub fn hair(c: &mut Canvas, x: f32, y: f32, w: f32) {
    c.rrect(x, y.round(), w, 1.0, 0.0, white(0.07));
}

/// The background of a chosen or hovered row.
pub fn row_bg(c: &mut Canvas, r: [f32; 4], on: bool, hover: bool) {
    if on || hover {
        c.rrect(r[0], r[1], r[2], r[3], 10.0, white(if on { 0.09 } else { 0.045 }));
    }
}

pub fn inside(r: [f32; 4], p: (f32, f32)) -> bool {
    p.0 >= r[0] && p.0 < r[0] + r[2] && p.1 >= r[1] && p.1 < r[1] + r[3]
}

/// The large heading of the sheet; returns its width.
pub fn heading(c: &mut Canvas, t: &mut Text, x: f32, cy: f32, label: &str) -> f32 {
    c.text(t, x, cy, label, &Style::ui(30.0, 700.0), fg())
}

/// The segmented switch in the middle of the header; returns the rect of every segment.
pub fn segments(c: &mut Canvas, t: &mut Text, ptr: (f32, f32), labels: &[&str], on: usize) -> Vec<[f32; 4]> {
    let st = Style::ui(13.0, 550.0);
    let seg = labels.iter().map(|l| t.width(&crate::i18n::tr(l), &st)).fold(52.0f32, f32::max) + 26.0;
    let total = seg * labels.len() as f32 + 6.0;
    // clear of the lights on the left
    let x0 = ((c.w() - total) / 2.0).max(92.0).round();
    c.rrect(x0, 8.0, total, 32.0, 16.0, white(0.07));
    let mut out = Vec::new();
    for (i, l) in labels.iter().enumerate() {
        let r = [x0 + 3.0 + i as f32 * seg, 11.0, seg, 26.0];
        if i == on || inside(r, ptr) {
            c.rrect(r[0], r[1], r[2], r[3], 13.0, white(if i == on { 0.16 } else { 0.06 }));
        }
        let tw = t.width(&crate::i18n::tr(l), &st);
        c.text(t, r[0] + (seg - tw) / 2.0, 24.0, l, &st, if i == on { fg() } else { faint() });
        out.push(r);
    }
    out
}

/// The round accent button of the main action; returns its rect.
pub fn fab(c: &mut Canvas, t: &mut Text, ptr: (f32, f32), cx: f32, cy: f32, icon: &str) -> [f32; 4] {
    let r = [cx - 19.0, cy - 19.0, 38.0, 38.0];
    c.rrect(r[0], r[1], r[2], r[3], 19.0, acc());
    if inside(r, ptr) {
        c.rrect(r[0], r[1], r[2], r[3], 19.0, white(0.18));
    }
    c.icon(t, cx, cy, icon, 17.0, ink());
    r
}

/// The small name in the middle of the header.
pub fn title(c: &mut Canvas, t: &mut Text, label: &str) {
    let st = Style::ui(13.0, 600.0);
    let tw = t.width(&crate::i18n::tr(label), &st);
    c.text(t, (c.w() - tw) / 2.0, 24.0, label, &st, fg2());
}
