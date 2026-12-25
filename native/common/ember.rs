// The default wallpaper when its photo is not on disk (a new install without glow-ember.png, and a GPU that
// cannot draw the live scene): the same three soft lights on near-black, computed. Shared by path between
// mist-ui (desktop, lock screen) and mist-wall.

// centre x, y; spread along and across (parts of the height); tilt (cos, sin); light added (RGB)
const LIGHTS: [([f32; 2], [f32; 2], [f32; 2], [f32; 3]); 3] = [
    ([0.17, 0.17], [0.44, 0.20], [0.995, 0.105], [50.0, 24.0, 64.0]),
    ([0.55, 0.50], [0.40, 0.11], [0.940, -0.342], [58.0, 26.0, 34.0]),
    ([0.87, 0.86], [0.50, 0.21], [0.940, -0.342], [114.0, 60.0, 30.0]),
];
const BASE: [f32; 3] = [18.0, 13.0, 14.0];

/// w x h opaque RGBA.
pub fn ember(w: u32, h: u32) -> Vec<u8> {
    let (wf, hf) = (w.max(1) as f32, h.max(1) as f32);
    let mut out = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        for x in 0..w {
            let mut c = BASE;
            for (at, spread, tilt, light) in &LIGHTS {
                let (dx, dy) = ((x as f32 + 0.5 - at[0] * wf) / hf, (y as f32 + 0.5) / hf - at[1]);
                let (u, v) = ((dx * tilt[0] + dy * tilt[1]) / spread[0], (dy * tilt[0] - dx * tilt[1]) / spread[1]);
                let k = (-0.5 * (u * u + v * v)).exp();
                for i in 0..3 {
                    c[i] += light[i] * k;
                }
            }
            // half a step of noise, else the slow gradients show bands
            let n = (52.982_918 * (0.067_110_56 * x as f32 + 0.005_837_15 * y as f32).fract()).fract();
            out.extend(c.map(|v| (v + n) as u8));
            out.push(255);
        }
    }
    out
}
