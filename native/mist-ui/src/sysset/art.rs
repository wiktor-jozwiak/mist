// The pages' icons in the sidebar and on Home: solid white shapes on a coloured tile, drawn for this size (the
// icon font's thin outlines vanish at 16 px). Each is an SVG body on a 24 x 24 grid; `TINT` is the tile's colour,
// for details cut out of a shape. Rendered once per size, at the exact pixels.
use super::pages::Page;
use crate::gfx::Rgba;
use std::collections::HashMap;
use std::rc::Rc;
use tiny_skia::Pixmap;

#[derive(Default)]
pub struct Art(HashMap<(Page, u32), Option<Rc<Pixmap>>>);

impl Art {
    pub fn tile(&mut self, p: Page, size: u32) -> Option<Rc<Pixmap>> {
        self.0.entry((p, size)).or_insert_with(|| render(p, size).map(Rc::new)).clone()
    }
}

fn hex(c: Rgba) -> String {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", b(c.0), b(c.1), b(c.2))
}

fn body(p: Page) -> &'static str {
    match p {
        Page::Home => r##"<path d="M12 2.8 2.6 10.6a1.1 1.1 0 0 0 .7 2H5V19a2 2 0 0 0 2 2h2.8v-5a2.2 2.2 0 0 1 4.4 0v5H17a2 2 0 0 0 2-2v-6.4h1.7a1.1 1.1 0 0 0 .7-2z"/>"##,
        Page::Network => r##"<g fill="none" stroke="#fff" stroke-width="2.7" stroke-linecap="round"><path d="M2.8 9.6a13.2 13.2 0 0 1 18.4 0"/><path d="M6.6 13.7a7.8 7.8 0 0 1 10.8 0"/></g><circle cx="12" cy="18" r="2.2"/>"##,
        Page::Bluetooth => r##"<path d="m6.8 7.6 10.2 8.8-5 4.6V3l5 4.6L6.8 16.4" fill="none" stroke="#fff" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/>"##,
        Page::Display => r##"<rect x="2" y="3.6" width="20" height="13.4" rx="2.6"/><rect x="7.4" y="18.8" width="9.2" height="2.2" rx="1.1" opacity=".7"/>"##,
        Page::Sound => r##"<path d="M12 4.7v14.6a1.1 1.1 0 0 1-1.8.8L6.3 16.6H4a2 2 0 0 1-2-2V9.4a2 2 0 0 1 2-2h2.3l3.9-3.5a1.1 1.1 0 0 1 1.8.8z"/><g fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round"><path d="M15.4 9a4.2 4.2 0 0 1 0 6"/><path d="M18.3 6a8.4 8.4 0 0 1 0 12" opacity=".7"/></g>"##,
        Page::Mouse | Page::Keys => r##"<path fill-rule="evenodd" d="M4.4 5.4h15.2A2.4 2.4 0 0 1 22 7.800v8.400a2.4 2.4 0 0 1-2.400 2.400H4.400A2.400 2.400 0 0 1 2 16.200V7.800a2.4 2.4 0 0 1 2.400-2.400zM5 8.200v2.200h2.200V8.200zM8.930 8.200v2.200h2.200V8.200zM12.870 8.200v2.200h2.200V8.200zM16.800 8.200v2.200H19V8.200zM7 13.400v2.200h10v-2.200z"/>"##,
        Page::Power => r##"<path d="M7.200 6.200a8 8 0 1 0 9.600 0M12 2.900v8.200" fill="none" stroke="#fff" stroke-width="2.700" stroke-linecap="round"/>"##,
        Page::Wallpaper => r##"<rect x="2" y="3.600" width="20" height="16.800" rx="3" opacity=".42"/><circle cx="8" cy="8.900" r="2.200"/><path d="M2 17.400v-1l4.300-3.700a1.300 1.300 0 0 1 1.700 0l2.300 2 4.700-4.800a1.300 1.300 0 0 1 1.900 0L22 15.200v2.200a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3z"/>"##,
        Page::Colors => r##"<path fill-rule="evenodd" d="M12 2.400a9.600 9.600 0 0 0 0 19.200c1.500 0 2.300-1 2.300-2.100 0-1.500-1.100-1.700-1.100-2.900 0-.9.700-1.600 1.700-1.600h2.200a4.500 4.500 0 0 0 4.500-4.500c0-4.500-4.300-8.100-9.600-8.100zM7 14.600a1.700 1.700 0 1 1 0-3.400 1.700 1.700 0 0 1 0 3.400zM8.900 9.200a1.700 1.700 0 1 1 0-3.400 1.700 1.700 0 0 1 0 3.400zM15 9.200a1.700 1.700 0 1 1 0-3.400 1.700 1.700 0 0 1 0 3.400z"/>"##,
        Page::Desktop | Page::DeskStyle | Page::DeskClock | Page::DeskSets | Page::Widget(_) => r##"<rect x="2.600" y="2.600" width="8.600" height="10.600" rx="2.200"/><rect x="12.800" y="2.600" width="8.600" height="6.600" rx="2.200" opacity=".6"/><rect x="2.600" y="14.800" width="8.600" height="6.600" rx="2.200" opacity=".6"/><rect x="12.800" y="10.800" width="8.600" height="10.600" rx="2.200"/>"##,
        Page::LockScreen => r##"<path d="M7.700 11V7.500a4.300 4.300 0 0 1 8.600 0V11" fill="none" stroke="#fff" stroke-width="2.500"/><rect x="4.200" y="10" width="15.600" height="11.600" rx="2.800"/><path d="M12 14.300v3" stroke="TINT" stroke-width="2.300" stroke-linecap="round"/>"##,
        Page::Multitask => r##"<rect x="6.800" y="2.800" width="15.200" height="12.400" rx="2.600" opacity=".55"/><rect x="1" y="7.600" width="17.400" height="14.600" rx="3.600" fill="TINT"/><rect x="2" y="8.600" width="15.400" height="12.600" rx="2.600"/><rect x="4.400" y="11" width="10.600" height="1.900" rx=".95" fill="TINT"/>"##,
        Page::Notif => r##"<path d="M12 2.200a6.700 6.700 0 0 0-6.700 6.700v3.700l-1.800 2.900a1.400 1.400 0 0 0 1.200 2.100h14.600a1.400 1.400 0 0 0 1.200-2.100l-1.800-2.900V8.900A6.700 6.700 0 0 0 12 2.200z"/><path d="M9.300 19.300a2.800 2.800 0 0 0 5.400 0z" opacity=".75"/>"##,
        Page::Apps | Page::Installed => r##"<rect x="2.600" y="2.600" width="8.600" height="8.600" rx="2.400"/><rect x="2.600" y="12.800" width="8.600" height="8.600" rx="2.400"/><rect x="12.800" y="12.800" width="8.600" height="8.600" rx="2.400"/><circle cx="17.100" cy="6.900" r="4.300" opacity=".65"/>"##,
        Page::Time => r##"<circle cx="12" cy="12" r="9.800"/><path d="M12 6.400V12l3.700 2.300" fill="none" stroke="TINT" stroke-width="2.300" stroke-linecap="round" stroke-linejoin="round"/>"##,
        Page::Access => r##"<circle cx="12" cy="4.500" r="2.600"/><path d="M4.300 9.200 10 10.600v4L7.900 21M19.700 9.200 14 10.600v4l2.100 6.400M10.300 11h3.400v3.300h-3.400z" fill="none" stroke="#fff" stroke-width="2.400" stroke-linecap="round" stroke-linejoin="round"/>"##,
        Page::Storage => r##"<path d="M6.300 4h11.400a2 2 0 0 1 1.900 1.300l2.200 6.200H2.200l2.200-6.200A2 2 0 0 1 6.300 4z" opacity=".6"/><rect x="2" y="12.600" width="20" height="7.800" rx="2.400"/><circle cx="17.800" cy="16.500" r="1.500" fill="TINT"/>"##,
        Page::Updates => r##"<g fill="none" stroke="#fff" stroke-width="2.600" stroke-linecap="round" stroke-linejoin="round"><path d="M20.200 11A8.300 8.300 0 0 0 5.400 7L3.800 8.800M3.800 3.800v5h5"/><path d="M3.800 13a8.300 8.300 0 0 0 14.800 4l1.600-1.800M20.200 20.200v-5h-5"/></g>"##,
        Page::About => r##"<circle cx="12" cy="12" r="9.800"/><circle cx="12" cy="7.500" r="1.500" fill="TINT"/><path d="M12 11.300v5.500" stroke="TINT" stroke-width="2.600" stroke-linecap="round"/>"##,
        Page::Accounts => r##"<circle cx="12" cy="7.600" r="4.800"/><path d="M12 14c-5 0-8.600 2.600-8.600 6 0 .9.700 1.600 1.600 1.600h14c.9 0 1.600-.7 1.600-1.600 0-3.400-3.600-6-8.600-6z"/>"##,
    }
}

fn render(p: Page, size: u32) -> Option<Pixmap> {
    let tint = p.tint();
    let (hi, lo) = (hex(tint.mix(Rgba(1.0, 1.0, 1.0, 1.0), 0.14)), hex(tint.mix(Rgba(0.0, 0.0, 0.0, 1.0), 0.14)));
    // the glyph takes 62 % of the tile
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><defs><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{hi}"/><stop offset="1" stop-color="{lo}"/></linearGradient></defs><rect width="100" height="100" rx="27" fill="url(#g)"/><g transform="translate(19 19) scale(2.5833)" fill="#fff">{}</g></svg>"##,
        body(p).replace("TINT", &hex(tint))
    );
    let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).ok()?;
    let mut pm = Pixmap::new(size, size)?;
    let k = size as f32 / 100.0;
    resvg::render(&tree, tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
    Some(pm)
}

#[test]
fn every_page_has_art() {
    for p in super::pages::ALL {
        let pm = render(p, 52).unwrap_or_else(|| panic!("{p:?}"));
        // the white shape is there, not only the tile (at twice the size: thin lines are all soft edge at 26 px)
        assert!(pm.pixels().iter().filter(|c| c.red() > 235 && c.green() > 235 && c.blue() > 235).count() > 40, "{p:?}");
    }
}
