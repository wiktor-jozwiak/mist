#version 440
// Lively live wallpapers (components/LiveWall.qml when a preset has shader: "fx"). Same uniform block as
// live.frag. Coordinates: q with y UP, height = 1, x = +-aspect / 2; T = seconds (tempo-scaled).
// mode 0 warp speed, 1 neon tunnel, 2 code rain, 3 plasma, 4 thunderstorm (soft, rare flashes),
// 5 campfire, 6 fireworks, 7 spiral galaxy, 8 black hole, 9 ocean swell, 10 kaleidoscope, 11 plexus,
// 12 equalizer (music lifts it), 13 orbits, 14 soap bubbles, 15 meteor shower, 16 meadow in the wind,
// 17 highway light trails, 18 vortex, 19 neon ribbons, 20 hologram globe, 21 DNA helix, 22 aurora over a
// mountain lake, 23 liquid chrome, 24 neon city in the rain, 25 ringed planet, 26 layered waves, 27 the deep
// (jellyfish), 28 total eclipse, 29 sky lanterns over water, 30 sakura, 31 crystal (low-poly sheet),
// 32 night train over a viaduct, 33 floating islands with waterfalls.
// c0 = base / shadow, c1..c3 = lights. opt = stars, vignette, brightness, music energy.
// Nothing strobes: flashes are rare, soft and local.
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float time;
    float mode;
    vec2 size;
    vec4 c0;
    vec4 c1;
    vec4 c2;
    vec4 c3;
    vec4 opt;
    vec4 sun;
};

float AA = 0.001;
const float PI = 3.14159265;
const float TAU = 6.2831853;

float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec2 hash2(vec2 p) { return vec2(hash(p), hash(p + 19.19)); }
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y);
}
float fbm(vec2 p) {
    float v = 0.0, a = 0.5;
    mat2 m = mat2(1.6, 1.2, -1.2, 1.6);
    for (int i = 0; i < 5; i++) { v += a * noise(p); p = m * p; a *= 0.5; }
    return v;
}
vec2 rot(vec2 p, float a) { float c = cos(a), s = sin(a); return vec2(c * p.x - s * p.y, s * p.x + c * p.y); }
float sdSeg(vec2 p, vec2 a, vec2 b) { vec2 pa = p - a, ba = b - a; float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0); return length(pa - ba * h); }
float fill(float d) { return smoothstep(AA, -AA, d); }
vec3 pal(float t) { return t < 0.5 ? mix(c1.rgb, c2.rgb, t * 2.0) : mix(c2.rgb, c3.rgb, t * 2.0 - 1.0); }
float stars(vec2 q, float sc, float t) {
    vec2 g = q * sc;
    vec2 id = floor(g), f = fract(g) - 0.5;
    float h = hash(id);
    if (h < 0.92) return 0.0;
    vec2 o = (hash2(id) - 0.5) * 0.6;
    float tw = 0.55 + 0.45 * sin(t * (0.8 + 2.5 * fract(h * 91.0)) + h * 40.0);
    return smoothstep(0.08 + 0.06 * fract(h * 13.0), 0.0, length(f - o)) * tw;
}

// ---------------------------------------------------------------- 0: warp speed
vec3 sWarp(vec2 q, float T) {
    float r = length(q), a = atan(q.y, q.x);
    vec3 col = c0.rgb + c1.rgb * 0.35 * exp(-r * 5.0);
    for (int l = 0; l < 3; l++) {
        float L = float(l);
        float n = 120.0 + 70.0 * L;
        float ai = floor((a / TAU + 0.5) * n);
        float h = hash(vec2(ai, L + 1.0));
        if (h < 0.35) continue;
        float ac = (ai + 0.5) / n * TAU - PI;
        float da = abs(a - ac) * r;
        float z = fract(h * 7.0 + T * (0.18 + 0.1 * L) * (0.6 + h));
        float rs = z * z * 1.3, len = 0.02 + 0.3 * z * z;
        float on = smoothstep(rs - len, rs - len * 0.6, r) * smoothstep(rs, rs - 0.01, r);
        col += mix(c2.rgb, c3.rgb, fract(h * 5.0)) * on * smoothstep(0.0012 + 0.003 * z, 0.0, da) * (0.25 + 0.9 * z);
    }
    return col;
}

// ---------------------------------------------------------------- 1: neon tunnel (a hexagonal tube of light rings)
vec3 sTunnel(vec2 q, float T) {
    q = rot(q, 0.12 * sin(T * 0.11));
    vec2 c = q + 0.04 * vec2(sin(T * 0.19), cos(T * 0.15));
    vec2 a = abs(c);
    float rh = max(max(a.x * 0.8660254 + a.y * 0.5, a.y), 0.003);
    float z = 0.2 / rh + T * 0.9;
    float id = floor(z);
    float fz = fract(z);
    float near = smoothstep(0.0, 0.3, rh);
    float ang = atan(c.y, c.x);
    // walls: a dim gradient, slats along the depth, seams at the corners
    vec3 col = mix(c0.rgb, c1.rgb * 0.55, near);
    col += c1.rgb * 0.18 * near * smoothstep(0.42, 0.5, abs(fract(z * 3.0) - 0.5));
    float seam = abs(fract(ang / TAU * 6.0) - 0.5);
    col += c2.rgb * 0.07 * near * smoothstep(0.488, 0.5, seam);
    // rings: alternating colours, a pulse runs down the tube
    float d = min(fz, 1.0 - fz);
    vec3 rc = mix(c2.rgb, c3.rgb, step(0.5, fract(id * 0.5)));
    float pulse = 0.6 + 0.6 * smoothstep(0.7, 1.0, sin(id * 0.9 - T * 1.6) * 0.5 + 0.5);
    float px = 0.2 / (rh * rh) * AA * 1.5;
    col += rc * (smoothstep(px + 0.012, 0.0, d) * 1.0 + exp(-d * 9.0) * 0.22) * smoothstep(0.0, 0.12, rh) * pulse;
    // light dust streaming past along the walls
    vec2 g = vec2(ang / TAU * 48.0, z * 1.5);
    vec2 gi = floor(g), gf = fract(g);
    float h = hash(gi);
    col += mix(c2.rgb, vec3(1.0), 0.5) * step(0.9, h) * smoothstep(0.25, 0.0, length((gf - 0.5) * vec2(1.0, 0.35))) * near * 0.5 * smoothstep(0.42, 0.22, rh);
    // the far end glows
    col += c3.rgb * 0.35 * exp(-rh * 14.0) + c2.rgb * 0.18 * exp(-rh * 5.0);
    return col;
}

// ---------------------------------------------------------------- 2: code rain
vec3 sCode(vec2 uv, float T) {
    vec2 px = uv * size;
    vec2 cell = vec2(14.0, 18.0);
    vec2 id = floor(px / cell), f = fract(px / cell);
    float rows = size.y / cell.y;
    vec3 col = c0.rgb;
    for (int l = 0; l < 2; l++) {
        float L = float(l);
        vec2 lid = id + vec2(L * 0.5, 0.0);
        float h = hash(vec2(lid.x, 3.0 + L));
        float sp = (5.0 + 9.0 * h) * (1.0 - 0.4 * L);
        float head = mod(T * sp + h * 200.0, rows + 40.0);
        float d = head - id.y;
        float b = d >= 0.0 && d < 30.0 ? exp(-d * 0.11) : 0.0;
        vec2 gp = floor(f * vec2(5.0, 7.0));
        float glyph = step(0.45, hash(gp + lid * 7.0 + floor(T * 1.5 + hash(lid) * 10.0) * 13.0));
        glyph *= step(0.5, gp.x) * step(gp.x, 3.5) * step(0.5, gp.y) * step(gp.y, 5.5);
        float k = L > 0.5 ? 0.35 : 1.0;
        col += c2.rgb * glyph * b * 0.85 * k;
        col += c3.rgb * glyph * step(0.0, d) * step(d, 1.0) * 0.9 * k;
        if (L < 0.5) break;
    }
    return col;
}

// ---------------------------------------------------------------- 3: plasma
vec3 sPlasma(vec2 q, float T) {
    float t = T * 0.35;
    float v = sin(q.x * 5.0 + t) + sin(q.y * 6.0 - t * 0.8) + sin((q.x + q.y) * 4.0 + t * 0.6)
            + sin(length(q - vec2(0.35 * sin(t * 0.5), 0.2 * cos(t * 0.7))) * 10.0 - t * 1.4);
    v = 0.5 + 0.125 * v;
    vec3 col = pal(fract(v + t * 0.05));
    col *= 0.55 + 0.45 * smoothstep(0.2, 0.9, 0.5 + 0.5 * sin(v * TAU * 2.0));
    return mix(c0.rgb, col, 0.55);
}

// ---------------------------------------------------------------- 4: thunderstorm (clouds lit from inside, rain, hills)
vec3 sStorm(vec2 q, float T) {
    // one flash every 7 s, two of three cycles, somewhere in the clouds: soft, never the whole screen
    float P = 7.0;
    float k = floor(T / P);
    float e = T - k * P;
    float h = hash(vec2(k, 3.7));
    float hx = size.x / max(size.y, 1.0) * 0.5;
    vec2 fp = vec2((h - 0.5) * 1.5 * hx, 0.2 + 0.12 * fract(h * 7.0));
    float fl = (exp(-e * 4.0) * 0.8 + 0.7 * exp(-abs(e - 0.22) * 25.0)) * step(0.33, fract(h * 13.0));
    vec3 col = mix(c1.rgb * 1.1, c0.rgb, smoothstep(-0.25, 0.5, q.y));
    vec2 cp = q * vec2(0.9, 2.0) + vec2(T * 0.012, 0.0);
    float cl = fbm(cp * 2.0 + vec2(0.0, T * 0.008));
    float cl2 = fbm(cp * 5.0 - vec2(T * 0.025, 0.0) + 7.0);
    float dens = smoothstep(0.3, 0.75, cl * 0.8 + cl2 * 0.3) * smoothstep(-0.12, 0.2, q.y);
    float lit = exp(-length((q - fp) * vec2(0.7, 1.5)) * 3.5) * fl;
    vec3 cc = mix(c1.rgb * 0.75, c2.rgb * 1.7, smoothstep(0.3, 0.8, cl2)) + c3.rgb * lit * (0.5 + cl2);
    // the cloud base glows a little from the towns below
    cc += c3.rgb * 0.05 * smoothstep(0.3, -0.05, q.y);
    col = mix(col, cc, dens);
    col += c3.rgb * 0.10 * lit;
    // the bolt: from the cloud base to the ground, only in the first half second
    float bf = exp(-e * 7.0) * step(0.33, fract(h * 13.0)) * step(0.5, fract(h * 29.0));
    if (bf > 0.02 && q.y < fp.y && q.y > -0.24) {
        float s = (fp.y - q.y) / (fp.y + 0.24);
        float bx = fp.x + 0.08 * (fbm(vec2(q.y * 5.0, k)) - 0.5) * 2.0 + 0.015 * (noise(vec2(q.y * 40.0, k)) - 0.5) + s * 0.05 * (h - 0.5);
        float d = abs(q.x - bx);
        col += mix(c3.rgb, vec3(1.0), 0.5) * (exp(-d * 1400.0) * 1.3 + exp(-d * 70.0) * 0.18) * bf;
    }
    // land: two rows of hills, a few lit windows, the light of the flash on the near ones
    float h1 = -0.2 + 0.035 * sin(q.x * 2.3 + 1.0) + 0.02 * noise(vec2(q.x * 6.0, 1.0));
    float h2 = -0.29 + 0.04 * sin(q.x * 1.7 + 4.0) + 0.015 * noise(vec2(q.x * 9.0, 5.0));
    col = mix(col, mix(c0.rgb, c1.rgb, 0.45) + c3.rgb * 0.05 * fl, smoothstep(h1 + AA, h1 - AA, q.y));
    if (q.y < h1 && q.y > h2) {
        vec2 wg = vec2(q.x * 90.0, q.y * 140.0);
        float wh = hash(floor(wg));
        col += vec3(1.0, 0.75, 0.45) * 0.55 * step(0.985, wh) * step(abs(fract(wg.x) - 0.5), 0.3) * step(abs(fract(wg.y) - 0.5), 0.3) * smoothstep(h1 - 0.06, h1 - 0.01, q.y);
    }
    col = mix(col, c0.rgb * 0.6 + c3.rgb * 0.04 * fl, smoothstep(h2 + AA, h2 - AA, q.y));
    // rain: two layers of slanted streaks, lit by the flash
    for (int i = 0; i < 2; i++) {
        float fi = float(i);
        vec2 rp = q;
        rp.x += rp.y * 0.2;
        vec2 rg = vec2(rp.x * (60.0 + 50.0 * fi), rp.y * (2.5 + 2.0 * fi) + T * (6.0 + 4.0 * fi));
        vec2 ri = floor(rg), rf = fract(rg);
        float hh = hash(ri + fi * 17.0);
        float drop = step(0.82, hh) * smoothstep(0.14, 0.0, abs(rf.x - 0.5)) * smoothstep(0.0, 0.35, rf.y) * smoothstep(1.0, 0.65, rf.y);
        col += mix(c2.rgb, c3.rgb, 0.5) * drop * (0.06 + 0.05 * fi) * (1.0 + 3.0 * fl);
    }
    return col;
}

// ---------------------------------------------------------------- 5: campfire (a clearing in the pines at night)
float pine(vec2 p, float H, float W) {
    if (p.y < 0.0 || p.y > H) return 0.0;
    float k = p.y / H;
    float tier = fract(k * 4.0 + 0.15);
    float w = W * (1.0 - k) * (0.5 + 0.5 * (1.0 - tier)) + 0.002;
    float trunk = step(abs(p.x), W * 0.07) * step(p.y, H * 0.14);
    return max(smoothstep(w + AA * 1.5, w - AA * 1.5, abs(p.x)) * step(H * 0.08, p.y), trunk);
}
float forest(vec2 q, float ground, float sp, float hmin, float hvar, float seed, float clear) {
    float t = 0.0;
    float cell = floor(q.x / sp);
    for (int c = -1; c <= 1; c++) {
        float id = cell + float(c);
        float h = hash(vec2(id, seed));
        float px = (id + 0.5) * sp + (h - 0.5) * sp * 0.6;
        if (abs(px) < clear) continue;
        float H = hmin + hvar * fract(h * 7.3);
        t = max(t, pine(vec2(q.x - px, q.y - ground), H, H * 0.3));
    }
    return t;
}
float flame(vec2 p, float T, float s, float h) {
    float y = p.y / h;
    if (y < -0.15 || y > 1.4) return 0.0;
    float n = fbm(vec2(p.x * 9.0 + s, p.y * 6.0 - T * 3.0));
    if (abs(p.x) > 0.16) return 0.0;
    float w = max(0.3 * h * pow(max(1.0 - y, 0.0), 0.75) * (0.65 + 0.6 * n), 1e-4);
    float xx = p.x + 0.05 * h / 0.25 * (noise(vec2(p.y * 7.0 - T * 2.4, s)) - 0.5) * y;
    float body = smoothstep(w, w * 0.15, abs(xx));
    return body * smoothstep(1.05, 0.5, y + 0.5 * (n - 0.5)) * smoothstep(-0.12, 0.03, y);
}
vec3 sFire(vec2 q, float T) {
    vec2 base = vec2(0.0, -0.27);
    float flick = 0.88 + 0.08 * sin(T * 7.3) * sin(T * 3.1 + 1.0) + 0.06 * (noise(vec2(T * 8.0, 0.0)) - 0.5);
    vec3 col = mix(c1.rgb, c0.rgb, smoothstep(-0.2, 0.5, q.y));
    col += vec3(1.0) * stars(q + 5.0, 70.0, T) * 0.55 * smoothstep(-0.05, 0.35, q.y);
    float lr = length((q - base - vec2(0.0, 0.06)) * vec2(0.75, 1.0));
    vec3 glow = c3.rgb * exp(-lr * 3.0) * 0.6 * flick;
    // forest: a hazy far row, a dark near row lit on the side facing the fire
    float f1 = forest(q, -0.16, 0.055, 0.12, 0.1, 1.0, 0.0);
    col = mix(col, mix(c1.rgb, c0.rgb, 0.35) * 1.15 + glow * 0.25, f1);
    float f2 = forest(q, -0.24, 0.11, 0.26, 0.2, 2.0, 0.3);
    col = mix(col, c0.rgb * 0.45 + glow * 0.5, f2);
    // the ground, warm around the fire
    float gy = -0.22 + 0.01 * noise(vec2(q.x * 7.0, 3.0));
    if (q.y < gy) col = c0.rgb * 0.75 + c1.rgb * 0.15 + glow * 1.1 * smoothstep(-0.5, gy, q.y);
    else col += glow * 0.45;
    // a ring of stones, the logs, embers
    for (int i = 0; i < 9; i++) {
        float a = float(i) / 9.0 * TAU + 0.3;
        vec2 sp = base + vec2(cos(a) * 0.105, sin(a) * 0.022 - 0.004);
        float d = length((q - sp) * vec2(1.0, 1.6)) - 0.016;
        float lit = 0.4 + 0.6 * smoothstep(-0.02, 0.02, -(q.x - sp.x) * sign(sp.x) + (q.y - sp.y));
        col = mix(col, mix(c0.rgb * 0.7, c3.rgb * 0.45, lit * 0.5) * flick, fill(d) * step(sin(a), 0.2));
    }
    float lg = min(sdSeg(q, base + vec2(-0.075, -0.012), base + vec2(0.06, 0.02)), sdSeg(q, base + vec2(0.075, -0.012), base + vec2(-0.06, 0.02))) - 0.011;
    col = mix(col, vec3(0.12, 0.06, 0.04) + c2.rgb * 0.5 * smoothstep(0.0, 0.03, q.y - base.y + 0.01) * flick, fill(lg));
    col += c2.rgb * 0.8 * exp(-abs(lg) * 120.0) * smoothstep(-0.02, 0.03, q.y - base.y) * flick;
    for (int i = 0; i < 9; i++) {
        float a = float(i) / 9.0 * TAU + 0.3;
        vec2 sp = base + vec2(cos(a) * 0.105, sin(a) * 0.022 - 0.004);
        float d = length((q - sp) * vec2(1.0, 1.6)) - 0.016;
        float lit = 0.4 + 0.6 * smoothstep(-0.02, 0.02, (q.y - sp.y) - (q.x - sp.x) * sign(sp.x));
        col = mix(col, mix(c0.rgb * 0.7, c3.rgb * 0.5, lit * 0.6) * flick, fill(d) * step(0.2, sin(a)) * 0.0 + fill(d) * step(sin(a), -0.2));
    }
    // flames: three tongues, red at the tips, white at the heart
    vec2 fp = q - base - vec2(0.0, 0.005);
    float f = max(flame(fp, T, 0.0, 0.25), max(flame(fp + vec2(0.035, 0.0), T * 1.1, 4.0, 0.17), flame(fp - vec2(0.04, 0.0), T * 0.95, 9.0, 0.19)));
    vec3 fc = mix(c2.rgb, c3.rgb, smoothstep(0.15, 0.7, f));
    fc = mix(fc, vec3(1.0, 0.95, 0.82), smoothstep(0.75, 1.0, f));
    col = mix(col, fc * 1.15, smoothstep(0.0, 0.3, f));
    col += c2.rgb * 0.25 * f;
    // smoke drifting up, sparks rising and swaying
    float sy = q.y - base.y - 0.2;
    float sm = fbm(vec2(q.x * 5.0 - sy * 1.5, sy * 3.0 - T * 0.4)) * smoothstep(0.0, 0.15, sy) * smoothstep(0.7, 0.2, sy) * exp(-abs(q.x - sy * 0.15) * 7.0);
    col += c1.rgb * 0.35 * sm;
    for (int i = 0; i < 26; i++) {
        float fi = float(i);
        float hh = hash(vec2(fi, 1.3));
        float life = 1.4 + 1.4 * fract(hh * 7.0);
        float a = mod(T + hh * 13.0, life) / life;
        vec2 pp = base + vec2((fract(hh * 3.1) - 0.5) * 0.08 + 0.05 * sin(a * 5.0 + hh * 20.0) * a, 0.06 + a * 0.5);
        float d = length(q - pp);
        float b = (1.0 - a) * (0.6 + 0.4 * sin(T * 20.0 + fi));
        col += c3.rgb * (exp(-d * 1100.0) * 1.6 + exp(-d * 160.0) * 0.12) * b;
    }
    return col;
}

// ---------------------------------------------------------------- 6: fireworks over a river city
vec3 fwBursts(vec2 p, float T, float hx) {
    vec3 acc = vec3(0.0);
    for (int b = 0; b < 5; b++) {
        float fb = float(b);
        float P = 4.6 + fb * 0.55;
        float tt = T + fb * 1.7;
        float cyc = floor(tt / P);
        float a = tt - cyc * P;
        float h = hash(vec2(fb * 7.1, cyc));
        vec2 apex = vec2((h - 0.5) * 1.6 * hx, 0.06 + 0.28 * fract(h * 5.3));
        vec2 launch = vec2(apex.x + (fract(h * 9.1) - 0.5) * 0.12, -0.24);
        float R = 0.11 + 0.1 * fract(h * 3.7);
        vec3 bc = mix(c2.rgb, c3.rgb, fract(h * 11.0));
        float rise = 1.0;
        if (a < rise) {
            float k = a / rise;
            k = 1.0 - (1.0 - k) * (1.0 - k);
            vec2 pos = mix(launch, apex, k);
            vec2 prv = mix(launch, apex, max(k - 0.15, 0.0));
            acc += c3.rgb * exp(-sdSeg(p, prv, pos) * 600.0) * 0.4 + vec3(1.0) * exp(-length(p - pos) * 800.0) * 0.9;
            continue;
        }
        float e = a - rise;
        vec2 g = vec2(0.0, -0.012);
        acc += bc * 0.10 * exp(-length(p - apex) * 4.0) * exp(-e * 1.5);
        if (length(p - apex - g * e * e * 0.5) > R * 1.25 + 0.05) continue;
        float fade = exp(-e * 0.95);
        acc += bc * 0.25 * exp(-length(p - apex) * 18.0) * exp(-e * 6.0);
        float e0 = max(e - 0.55, 0.0);
        for (int k = 0; k < 44; k++) {
            float fk = float(k);
            float hk = hash(vec2(fk, cyc + fb * 3.0));
            float ang = fk / 44.0 * TAU + hk * 0.25;
            float sp = R * (0.72 + 0.28 * hk);
            vec2 dir = vec2(cos(ang), sin(ang));
            vec2 p1 = apex + dir * sp * (1.0 - exp(-e * 2.6)) + g * e * e;
            vec2 p0 = apex + dir * sp * (1.0 - exp(-e0 * 2.6)) + g * e0 * e0;
            float d = sdSeg(p, p0, p1);
            float tw = 0.55 + 0.45 * sin(e * 26.0 + hk * 40.0);
            acc += bc * (exp(-d * 330.0) * 1.1 + exp(-d * 60.0) * 0.07) * fade * mix(1.0, tw, smoothstep(0.9, 1.8, e));
            acc += mix(bc, vec3(1.0), 0.6) * exp(-length(p - p1) * 1000.0) * fade * 0.7 * smoothstep(0.05, 0.35, e);
        }
    }
    return acc;
}
float skyline(vec2 q, float hz, out float win) {
    float x = q.x * 24.0;
    float id = floor(x);
    float h = hash(vec2(id, 4.0));
    float top = hz + 0.02 + 0.07 * h * h + 0.06 * step(0.9, h);
    win = 0.0;
    if (q.y > top || q.y < hz) return 0.0;
    vec2 wg = vec2(fract(x) * 6.0, (q.y - hz) * 180.0);
    win = step(0.8, hash(floor(wg) + id * 13.0)) * step(abs(fract(wg.x) - 0.5), 0.25) * step(abs(fract(wg.y) - 0.5), 0.25) * step(0.1, fract(x)) * step(fract(x), 0.9);
    return 1.0;
}
vec3 sFireworks(vec2 q, float T) {
    float hx = size.x / max(size.y, 1.0) * 0.5;
    float hz = -0.24;
    vec3 col = mix(c1.rgb * 0.6, c0.rgb, smoothstep(hz, 0.5, q.y));
    col += vec3(1.0) * stars(q + 9.0, 70.0, T) * 0.35 * smoothstep(0.0, 0.4, q.y);
    if (q.y >= hz) {
        col += fwBursts(q, T, hx);
        float win;
        float b = skyline(q, hz, win);
        col = mix(col, c0.rgb * 0.8 + c1.rgb * 0.1, b);
        col += vec3(1.0, 0.8, 0.5) * 0.55 * win;
    } else {
        float d = hz - q.y;
        vec2 m = vec2(q.x + 0.006 * sin(q.y * 130.0 + T * 1.4) * (0.4 + d * 4.0), 2.0 * hz - q.y);
        vec3 r = mix(c1.rgb * 0.6, c0.rgb, smoothstep(hz, 0.5, m.y)) + fwBursts(m, T, hx);
        float win;
        float b = skyline(m, hz, win);
        r = mix(r, c0.rgb * 0.8, b) + vec3(1.0, 0.8, 0.5) * 0.4 * win * (0.6 + 0.4 * sin(q.y * 300.0 + T * 2.0));
        col = r * (0.5 - 0.6 * d) + c0.rgb * 0.35;
    }
    return col;
}

// ---------------------------------------------------------------- 7: spiral galaxy
vec3 sGalaxy(vec2 q, float T) {
    vec3 col = c0.rgb + vec3(1.0) * stars(q + 5.0, 60.0, T) * 0.5;
    vec2 g = rot(q, 0.4);
    g.y *= 2.0;
    float r = length(g), a = atan(g.y, g.x);
    float sw = a + T * 0.04 - log(r + 0.02) * 2.4;
    float arms = pow(0.5 + 0.5 * cos(sw * 2.0), 3.0);
    float dust = fbm(rot(g, T * 0.04 - r * 3.0) * 6.0);
    float dens = exp(-r * 3.2) * (0.25 + 0.95 * arms) * (0.4 + 0.9 * dust);
    col += mix(c1.rgb, c2.rgb, arms) * dens * 1.4;
    col += c3.rgb * exp(-r * 18.0) * 1.1;
    vec2 sp = rot(g * 40.0, T * 0.04 * (1.0 + 2.0 / (r + 0.3)));
    col += vec3(0.9, 0.9, 1.0) * step(0.97, hash(floor(sp))) * dens * 1.5;
    return col;
}

// ---------------------------------------------------------------- 8: black hole
vec3 sHole(vec2 q, float T) {
    float r = length(q);
    vec2 lq = q * (1.0 + 0.012 / max(r * r, 0.004));
    vec3 col = c0.rgb + vec3(1.0) * stars(lq, 60.0, T) * 0.8;
    col += c1.rgb * 0.15 * fbm(lq * 2.0);
    vec2 v = vec2(q.x, q.y * 3.6);
    float rr = length(v);
    float ang = atan(v.y, v.x);
    float swirl = fbm(vec2(ang * 3.0 + T * 0.5 / (rr + 0.1), rr * 14.0));
    float disk = smoothstep(0.1, 0.14, rr) * smoothstep(0.55, 0.2, rr);
    float dop = 1.0 + 0.7 * (-q.x / max(rr, 0.05));
    vec3 hot = mix(c2.rgb, c3.rgb, smoothstep(0.35, 0.12, rr));
    vec3 dc = hot * disk * (0.4 + 0.9 * swirl) * dop;
    // the far half of the disk bent over the top of the hole
    float arc = abs(length(q - vec2(0.0, 0.0)) - 0.105);
    vec3 halo = hot * smoothstep(0.03, 0.0, arc) * 0.8 * (0.6 + 0.4 * fbm(vec2(atan(q.y, q.x) * 4.0 - T * 0.6, 1.0)));
    if (q.y > 0.0) col += dc * 0.8;
    col += halo;
    col = mix(col, vec3(0.0), smoothstep(0.088, 0.082, r));
    if (q.y <= 0.0) col += dc;
    col += hot * 0.6 * smoothstep(0.004, 0.0, abs(r - 0.09));
    return col;
}

// ---------------------------------------------------------------- 9: ocean swell
vec3 sOcean(vec2 q, float T) {
    float hy = 0.08;
    vec3 col = mix(c1.rgb, c0.rgb, smoothstep(hy, 0.5, q.y));
    vec2 mc = vec2(0.35, 0.28);
    col += c3.rgb * 0.25 * exp(-length(q - mc) * 5.0);
    col = mix(col, mix(c3.rgb, vec3(1.0), 0.5), smoothstep(0.052, 0.048, length(q - mc)));
    for (int i = 0; i < 7; i++) {
        float fi = float(i);
        float k = fi / 6.0;
        float y0 = hy - 0.02 - k * k * 0.55;
        float amp = 0.006 + 0.05 * k * k;
        float fr = 14.0 - 10.0 * k;
        float sp = 0.4 + 0.6 * k;
        float x = q.x * fr + T * sp + fi * 1.7;
        float yw = y0 + amp * (sin(x) + 0.35 * sin(x * 2.3 + T * 0.7));
        if (q.y < yw) {
            float depth = yw - q.y;
            vec3 wc = mix(c2.rgb, c0.rgb, 0.35 + 0.5 * k) * (0.85 + 0.25 * smoothstep(0.03, 0.0, depth));
            float foam = smoothstep(0.005 + 0.01 * k, 0.0, depth) * smoothstep(0.3, 1.0, sin(x - 0.6));
            col = mix(wc, vec3(0.9, 0.95, 1.0), foam * 0.8);
            col += c3.rgb * 0.25 * exp(-pow((q.x - mc.x) * (3.0 + 6.0 * k), 2.0)) * smoothstep(0.5, 1.0, sin(x * 3.0 + q.y * 90.0)) * (1.0 - k);
        }
    }
    return col;
}

// ---------------------------------------------------------------- 10: kaleidoscope
vec3 sKaleido(vec2 q, float T) {
    q = rot(q, T * 0.05);
    float r = length(q), a = atan(q.y, q.x);
    float n = 8.0;
    float seg = TAU / n;
    a = mod(a, seg);
    a = abs(a - seg * 0.5);
    vec2 p = r * vec2(cos(a), sin(a));
    vec2 w = vec2(fbm(p * 3.0 + T * 0.12), fbm(p * 3.0 - T * 0.1 + 4.0));
    float f = fbm(p * 4.0 + w * 2.5 - vec2(T * 0.08, 0.0));
    vec3 col = pal(fract(f * 1.6 + r * 0.6 - T * 0.03));
    col *= 0.35 + 0.9 * smoothstep(0.35, 0.8, f);
    col += c3.rgb * smoothstep(0.02, 0.0, abs(fract(f * 6.0) - 0.5) - 0.46) * 0.25;
    return mix(c0.rgb, col, (smoothstep(0.75, 0.05, r) * 0.6 + 0.4) * 0.7);
}

// ---------------------------------------------------------------- 11: plexus
vec2 plexPt(vec2 id, float T) {
    vec2 h = hash2(id);
    return id + 0.5 + 0.4 * vec2(sin(T * (0.3 + 0.4 * h.x) + h.y * TAU), cos(T * (0.25 + 0.4 * h.y) + h.x * TAU));
}
vec3 sPlexus(vec2 q, float T) {
    vec3 col = mix(c0.rgb, c1.rgb * 0.5, smoothstep(0.6, -0.5, q.y));
    vec2 g = q * 6.0 + vec2(T * 0.05, 0.0);
    vec2 id = floor(g);
    vec2 pts[9];
    int n = 0;
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) { pts[n] = plexPt(id + vec2(i, j), T); n++; }
    // 12 links per pixel: the centre point to its 8 neighbours + the 4 links around it
    float lines = 0.0;
    for (int k = 0; k < 12; k++) {
        int a = k < 8 ? 4 : (k == 8 ? 1 : k == 9 ? 1 : k == 10 ? 7 : 7);
        int b = k < 8 ? (k < 4 ? k : k + 1) : (k == 8 ? 3 : k == 9 ? 5 : k == 10 ? 3 : 5);
        float len = length(pts[a] - pts[b]);
        if (len > 1.35) continue;
        lines += smoothstep(0.022, 0.0, sdSeg(g, pts[a], pts[b])) * smoothstep(1.35, 0.6, len);
    }
    for (int i = 0; i < 9; i++) {
        float pd = length(g - pts[i]);
        col += c3.rgb * (smoothstep(0.07, 0.0, pd) * 0.9 + exp(-pd * 12.0) * 0.12);
    }
    col += mix(c2.rgb, c3.rgb, 0.5 + 0.5 * sin(q.x * 2.0 + T * 0.2)) * min(lines, 1.5) * 0.45;
    return col;
}

// ---------------------------------------------------------------- 12: equalizer
vec3 sEq(vec2 q, float T, float e, float asp) {
    vec3 col = mix(c0.rgb, c1.rgb * 0.5, smoothstep(0.5, -0.5, q.y));
    float n = 56.0;
    float x = (q.x / asp + 0.5) * n;
    float i = floor(x);
    float fx = fract(x);
    float lvl = pow(noise(vec2(i * 0.35, T * 2.2)), 1.4) * 0.8 + 0.2 * noise(vec2(i * 0.9, T * 5.0));
    lvl *= 0.55 + 0.7 * e;
    float hgt = 0.04 + 0.42 * lvl;
    float base = -0.3;
    float bar = step(0.12, fx) * step(fx, 0.88);
    float y = q.y - base;
    vec3 bc = pal(clamp(y / 0.5, 0.0, 1.0));
    if (y > 0.0 && y < hgt) col = mix(col, bc, bar * (0.6 + 0.4 * step(0.25, fract(y * 60.0))));
    float cap = hgt + 0.02 + 0.03 * pow(noise(vec2(i * 0.35, (T - 0.3) * 2.2)), 1.4);
    col = mix(col, c3.rgb, bar * smoothstep(0.004, 0.0, abs(y - cap)));
    if (y < 0.0 && -y < hgt * 0.6) col = mix(col, bc, bar * 0.18 * (1.0 + y / (hgt * 0.6)));
    col += c2.rgb * 0.08 * exp(-abs(y) * 6.0);
    return col;
}

// ---------------------------------------------------------------- 13: orbits (a solar system on a tilted plane)
vec3 planetCol(float i) {
    if (i < 0.5) return vec3(0.62, 0.55, 0.5);
    if (i < 1.5) return vec3(0.9, 0.72, 0.45);
    if (i < 2.5) return vec3(0.3, 0.55, 0.95);
    if (i < 3.5) return vec3(0.85, 0.42, 0.28);
    if (i < 4.5) return vec3(0.85, 0.7, 0.52);
    return vec3(0.45, 0.75, 0.9);
}
vec3 drawPlanet(vec3 col, vec2 q, float i, float T, bool front) {
    const float TILT = 0.3;
    float R = 0.1 + 0.075 * i + 0.012 * i * i;
    float a = T * 0.35 / pow(R / 0.1, 1.5) + hash(vec2(i, 2.0)) * TAU;
    float depth = sin(a);
    if ((depth < 0.0) != front) return col;
    vec2 pos = vec2(cos(a) * R, depth * R * TILT);
    float pr = (0.011 + 0.006 * i - 0.0008 * i * i + (i > 3.5 && i < 4.5 ? 0.008 : 0.0)) * (1.0 - 0.12 * depth);
    vec2 lp = (q - pos) / pr;
    float rl = length(vec2(lp.x, lp.y / 0.32));
    bool ringed = i > 3.5 && i < 4.5;
    float ring = ringed ? smoothstep(1.45, 1.55, rl) * smoothstep(2.35, 2.25, rl) * (0.6 + 0.4 * sin(rl * 22.0)) : 0.0;
    if (ringed && lp.y > 0.0) col = mix(col, vec3(0.85, 0.75, 0.6) * 0.75, ring * 0.8);
    float l2 = dot(lp, lp);
    if (l2 < 1.0) {
        vec3 n = vec3(lp, sqrt(1.0 - l2));
        vec3 L = normalize(vec3(-pos, 0.22 * length(pos)));
        float dif = max(dot(n, L), 0.0);
        vec3 pc = planetCol(i);
        if (i > 4.5 || (i > 3.5 && i < 4.5)) pc *= 0.85 + 0.15 * sin(lp.y * 9.0 + i);
        if (i > 1.5 && i < 2.5) pc = mix(pc, vec3(0.3, 0.6, 0.35), smoothstep(0.55, 0.65, noise(lp * 2.5 + 3.0)));
        float aa = smoothstep(1.0, 1.0 - 2.5 * AA / pr, sqrt(l2));
        col = mix(col, pc * (0.04 + 1.1 * dif) + c2.rgb * 0.05 * pow(1.0 - n.z, 3.0), aa);
    }
    if (ringed && lp.y <= 0.0) col = mix(col, vec3(0.85, 0.75, 0.6) * 0.8, ring * 0.85);
    col += c3.rgb * 0.0;
    return col;
}
vec3 sOrbits(vec2 q, float T) {
    const float TILT = 0.3;
    vec2 mw = rot(q, 0.45);
    float band = exp(-mw.y * mw.y * 16.0) * (0.35 + 0.65 * fbm(mw * vec2(3.0, 9.0) + 2.0));
    vec3 col = c0.rgb + mix(c1.rgb, c2.rgb, 0.25) * band * 0.4;
    col += vec3(1.0) * (stars(q + 1.0, 90.0, T) * 0.55 + stars(q * 1.3 + 7.0, 45.0, T) * 0.5 * band);
    // the orbits and an asteroid belt
    vec2 u = vec2(q.x, q.y / TILT);
    float L = length(u);
    for (int i = 0; i < 6; i++) {
        float fi = float(i);
        float R = 0.1 + 0.075 * fi + 0.012 * fi * fi;
        float d = abs(L - R) * mix(1.0, TILT, abs(u.y) / max(L, 1e-4));
        col += c2.rgb * 0.13 * exp(-d * 700.0) * (q.y > 0.0 ? 0.6 : 1.0);
    }
    float ba = atan(u.y, u.x) - T * 0.02;
    vec2 bg = vec2(ba * 70.0, L * 120.0);
    float bh = hash(floor(bg));
    col += c3.rgb * 0.5 * step(0.9, bh) * smoothstep(0.35, 0.0, length(fract(bg) - 0.5)) * smoothstep(0.01, 0.0, abs(L - 0.405) - 0.025) * (q.y > 0.0 ? 0.6 : 1.0);
    for (int i = 0; i < 6; i++) col = drawPlanet(col, q, float(i), T, false);
    // the sun
    float r = length(q * vec2(1.0, 1.0));
    float flare = 0.85 + 0.15 * fbm(vec2(atan(q.y, q.x) * 3.0, T * 0.3));
    col += c3.rgb * (exp(-r * 9.0) * 0.55 * flare + exp(-r * 30.0) * 0.6);
    col = mix(col, mix(c3.rgb, vec3(1.0), 0.6), smoothstep(0.042 + AA, 0.042 - AA, r));
    for (int i = 0; i < 6; i++) col = drawPlanet(col, q, float(i), T, true);
    return col;
}

// ---------------------------------------------------------------- 14: soap bubbles (thin-film colours, highlights)
vec3 sBubbles(vec2 q, float T) {
    float hx = size.x / max(size.y, 1.0) * 0.5;
    vec3 col = mix(c0.rgb, c1.rgb, smoothstep(-0.7, 0.7, q.y) * 0.85);
    for (int i = 0; i < 10; i++) {
        float fi = float(i);
        float h = hash(vec2(fi, 4.2));
        vec2 bp = vec2((fract(h * 13.0 + fi * 0.618) - 0.5) * 2.0 * hx, fract(h * 7.0) - 0.5) + 0.03 * vec2(sin(T * 0.07 + fi), cos(T * 0.05 + fi));
        float r = 0.05 + 0.09 * fract(h * 3.0);
        col += mix(c2.rgb, c3.rgb, fract(h * 5.0)) * 0.035 * smoothstep(r, r * 0.8, length(q - bp));
    }
    for (int i = 0; i < 14; i++) {
        float fi = float(i);
        float h = hash(vec2(fi * 1.7, 9.1));
        float z = fract(h * 5.7 + fi * 0.29);
        float R = mix(0.03, 0.13, z * z);
        float yy = mod(fract(h * 3.3) * 1.7 + T * (0.012 + 0.02 * z), 1.7) - 0.85;
        float xx = (fract(h * 11.1 + fi * 0.618) - 0.5) * 2.0 * hx + 0.04 * sin(T * 0.3 + fi * 2.0 + yy * 3.0);
        vec2 p = q - vec2(xx, yy);
        if (dot(p, p) > R * R * 1.2) continue;
        float wob = 1.0 + 0.035 * sin(T * 1.7 + fi * 3.0);
        p *= vec2(wob, 1.0 / wob);
        float r = length(p);
        float rr = r / R;
        float inside = smoothstep(R + AA, R - AA, r);
        float th = fbm(p / R * 1.4 + vec2(T * 0.12, -T * 0.09) + fi * 3.0) * 1.6 + rr * rr * 0.7 + T * 0.03;
        vec3 film = 0.55 + 0.45 * cos(TAU * (th + vec3(0.0, 0.33, 0.67)));
        film = mix(film, c2.rgb, 0.2);
        float dim = mix(0.55, 1.0, z);
        float a = inside * (0.05 + 0.6 * pow(rr, 5.0));
        col = mix(col, film * dim * 1.2, a);
        col += film * 0.35 * exp(-abs(rr - 0.985) * 60.0) * inside * dim;
        // a window reflected on top, a small one opposite
        vec2 w = p / R - vec2(-0.36, 0.42);
        col += vec3(1.0) * 0.6 * smoothstep(0.3, 0.05, length(w * vec2(1.0, 1.7))) * inside * dim;
        col += vec3(1.0) * 0.25 * smoothstep(0.12, 0.0, length(p / R - vec2(0.42, -0.4))) * inside * dim;
    }
    return col;
}

// ---------------------------------------------------------------- 15: meteor shower
vec3 sMeteors(vec2 q, float T) {
    vec3 col = mix(c1.rgb, c0.rgb, smoothstep(-0.5, 0.5, q.y));
    col += vec3(1.0) * stars(q, 70.0, T) * 0.8 + vec3(0.8, 0.9, 1.0) * stars(q + 2.0, 30.0, T) * 0.4;
    vec2 dir = normalize(vec2(-1.0, -0.55));
    for (int k = 0; k < 8; k++) {
        float fk = float(k);
        float P = 2.2 + fk * 0.31;
        float tt = T + fk * 0.9;
        float seed = floor(tt / P) + fk * 11.0;
        float ph = (tt - floor(tt / P) * P) / 0.9;
        if (ph > 1.0) continue;
        vec2 h = hash2(vec2(seed, 3.0));
        vec2 head = vec2(-0.2 + h.x * 1.2, 0.1 + h.y * 0.4) + dir * ph * 0.7;
        vec2 rel = q - head;
        float along = dot(rel, -dir);
        float across = abs(dot(rel, vec2(-dir.y, dir.x)));
        float tail = step(0.0, along) * smoothstep(0.22, 0.0, along) * smoothstep(0.003, 0.0, across);
        col += mix(c3.rgb, vec3(1.0), 0.6) * (tail + exp(-length(rel) * 200.0)) * sin(ph * PI) * 0.9;
    }
    float g = -0.38 + 0.03 * sin(q.x * 4.0) + 0.02 * noise(vec2(q.x * 20.0, 1.0));
    if (q.y < g) col = c0.rgb * 0.4;
    return col;
}

// ---------------------------------------------------------------- 16: meadow in the wind
vec3 sMeadow(vec2 q, float T) {
    vec3 col = mix(c3.rgb, c1.rgb, smoothstep(-0.2, 0.5, q.y));
    vec2 sc = vec2(-0.3, -0.12);
    col += c3.rgb * 0.5 * exp(-length(q - sc) * 4.0);
    col = mix(col, vec3(1.0, 0.9, 0.7), smoothstep(0.062, 0.058, length(q - sc)));
    for (int b = 0; b < 4; b++) {
        float fb = float(b);
        float ph = fract(T * 0.02 + fb * 0.25);
        vec2 bp = vec2(-1.0 + ph * 2.2, 0.15 + 0.08 * fb + 0.02 * sin(T + fb));
        vec2 r = q - bp;
        float wing = sin(T * 7.0 + fb) * 0.008;
        float bird = min(sdSeg(r, vec2(-0.015, wing), vec2(0.0, 0.0)), sdSeg(r, vec2(0.0, 0.0), vec2(0.015, wing)));
        col = mix(col, c0.rgb, smoothstep(0.0025, 0.0, bird));
    }
    for (int l = 0; l < 4; l++) {
        float L = float(l);
        float k = L / 3.0;
        float y0 = -0.08 - 0.12 * L;
        float dens = 120.0 + 80.0 * L;
        float xi = floor(q.x * dens);
        for (int j = -1; j <= 1; j++) {
            float id = xi + float(j);
            float h = hash(vec2(id, L));
            float bx = (id + 0.5) / dens;
            float hgt = (0.06 + 0.12 * h) * (0.6 + 0.6 * k);
            float t = clamp((q.y - y0) / hgt, 0.0, 1.0);
            float gust = 0.5 + 0.5 * sin(bx * 3.0 - T * 1.4 + L);
            float bend = (0.01 + 0.05 * gust) * t * t * (0.5 + k);
            float d = abs(q.x - bx - bend) - 0.004 * (1.0 - t) * (0.7 + k);
            if (q.y > y0 - 0.2 && q.y < y0 + hgt && d < 0.0) col = mix(c2.rgb * (0.4 + 0.5 * t), c0.rgb, 0.6 * k) * (0.5 + 0.5 * (1.0 - k));
        }
        if (q.y < y0) col = mix(c2.rgb * 0.35, c0.rgb, 0.5 + 0.4 * k);
    }
    return col;
}

// ---------------------------------------------------------------- 17: highway light trails
vec3 sHighway(vec2 q, float T) {
    float hy = 0.02;
    vec3 col = mix(c1.rgb, c0.rgb, smoothstep(hy, 0.5, q.y));
    float bx = floor(q.x * 22.0);
    float bh = hy + 0.05 + 0.18 * hash(vec2(bx, 1.0)) * smoothstep(0.1, 0.9, abs(q.x));
    if (q.y > hy && q.y < bh) {
        col = c0.rgb * 0.8;
        vec2 w = floor(vec2(q.x * 150.0, q.y * 120.0));
        col += vec3(1.0, 0.8, 0.5) * 0.4 * step(0.8, hash(w)) * step(0.5, fract(q.x * 150.0)) * step(0.4, fract(q.y * 120.0));
    }
    if (q.y < hy) {
        float z = 0.25 / (hy - q.y + 0.004);
        float cx = 0.4 * sin(z * 0.08 + 1.0) - 0.4 * sin(1.0);
        float lat = (q.x - cx / z * 3.0) * z;
        col = c0.rgb * 0.7;
        float fog = exp(-(hy - q.y) * 3.0);
        for (int i = 0; i < 6; i++) {
            float fi = float(i);
            float lane = (fi - 2.5) * 0.35;
            float d = abs(lat - lane);
            bool away = i < 3;
            vec3 lc = away ? vec3(1.0, 0.18, 0.12) : vec3(1.0, 0.92, 0.75);
            float flow = 0.6 + 0.4 * sin(z * 0.6 + (away ? -T * 3.0 : T * 4.0) + fi * 2.0);
            col += lc * smoothstep(0.06, 0.0, d) * flow * 0.7 * (0.3 + 0.7 * fog);
            col += lc * exp(-d * 5.0) * 0.05;
        }
        float dash = step(0.5, fract(z * 0.4 - T * 2.0)) * smoothstep(0.03, 0.0, abs(lat));
        col += vec3(0.6) * dash * 0.25;
    }
    col += c3.rgb * 0.25 * exp(-abs(q.y - hy) * 30.0);
    return col;
}

// ---------------------------------------------------------------- 18: vortex
vec3 sVortex(vec2 q, float T) {
    float r = length(q) + 1e-4, a = atan(q.y, q.x);
    // logarithmic spiral arms, soft gaussian bands, a slow breathing drift; no noise blotches
    float u = a / TAU * 3.0 + log(r) * 1.35 - T * 0.06;
    float band = 0.5 + 0.5 * cos(u * TAU);
    band = pow(band, 2.5);
    float u2 = a / TAU * 5.0 - log(r) * 0.9 + T * 0.035;
    float fine = pow(0.5 + 0.5 * cos(u2 * TAU), 6.0);
    vec3 tint = pal(0.5 + 0.5 * sin(log(r) * 1.6 + 0.6 * sin(a + T * 0.05) - T * 0.03));
    float fade = smoothstep(0.015, 0.25, r) * exp(-r * 1.6);
    vec3 col = c0.rgb;
    col += tint * band * fade * 1.05;
    col += mix(c3.rgb, vec3(1.0), 0.3) * fine * fade * 0.35;
    col += c3.rgb * 0.5 * exp(-r * 14.0);
    col += vec3(1.0) * stars(q, 55.0, T) * 0.35 * (1.0 - fade);
    return col;
}

// ---------------------------------------------------------------- 19: neon ribbons
vec3 sRibbons(vec2 q, float T) {
    vec3 col = c0.rgb;
    for (int i = 0; i < 4; i++) {
        float fi = float(i);
        float y = 0.18 * sin(q.x * (1.6 + 0.3 * fi) + T * (0.5 + 0.15 * fi) + fi * 1.9) + 0.06 * sin(q.x * 4.0 - T * 0.7 + fi) + (fi - 1.5) * 0.06;
        float tw = cos(q.x * (3.0 + fi) + T * (0.8 + 0.2 * fi) + fi);
        float th = 0.004 + 0.03 * abs(tw);
        float d = abs(q.y - y);
        vec3 rc = pal(fract(fi * 0.3 + q.x * 0.15 + T * 0.02));
        float body = smoothstep(th, th - 0.003, d);
        col = mix(col, rc * (0.45 + 0.55 * abs(tw)) + vec3(0.2) * pow(abs(tw), 8.0), body * 0.85);
        col += rc * 0.0035 / (d + 0.01) * 0.25;
    }
    return col;
}

// ---------------------------------------------------------------- 20: hologram globe
vec3 sGlobe(vec2 q, float T) {
    vec3 col = c0.rgb + c1.rgb * 0.25 * exp(-length(q) * 3.0);
    float R = 0.33;
    vec2 c = q - vec2(0.0, 0.0);
    float r = length(c);
    col += c2.rgb * 0.35 * smoothstep(0.02, 0.0, abs(r - R)) + c2.rgb * 0.15 * exp(-abs(r - R) * 30.0);
    if (r < R) {
        for (int side = 0; side < 2; side++) {
            float z = sqrt(R * R - r * r) * (side == 0 ? 1.0 : -1.0);
            vec3 n = vec3(c.x, c.y, z) / R;
            float tilt = 0.4;
            n = vec3(n.x, n.y * cos(tilt) - n.z * sin(tilt), n.y * sin(tilt) + n.z * cos(tilt));
            float ang = T * 0.25;
            n = vec3(n.x * cos(ang) + n.z * sin(ang), n.y, -n.x * sin(ang) + n.z * cos(ang));
            float lat = asin(clamp(n.y, -1.0, 1.0)), lon = atan(n.x, n.z);
            vec2 g = vec2(lon, lat) / (PI / 12.0);
            vec2 w = fwidth(g);
            vec2 gl = 1.0 - smoothstep(vec2(0.0), 1.5 * w, abs(fract(g) - 0.5) - 0.45);
            float line = max(gl.x, gl.y);
            float land = smoothstep(0.5, 0.56, noise(vec2(lon * 1.5, lat * 2.0) + 3.0) * 0.65 + noise(vec2(lon * 4.0, lat * 5.0)) * 0.35);
            float k = side == 0 ? 1.0 : 0.3;
            col += c3.rgb * line * 0.45 * k + c2.rgb * land * 0.3 * k;
            if (side == 0) col += c2.rgb * 0.08;
        }
        col *= 0.85 + 0.15 * step(0.5, fract(q.y * size.y / 4.0 + T * 2.0));
    }
    return col;
}

// ---------------------------------------------------------------- 21: DNA helix
vec3 sDNA(vec2 q, float T) {
    vec3 col = c0.rgb + c1.rgb * 0.2 * exp(-abs(q.y) * 4.0);
    vec2 p = rot(q, -0.25);
    float ph = p.x * 9.0 + T * 0.9;
    float A = 0.11;
    for (int s = 0; s < 2; s++) {
        float o = float(s) * PI;
        float y = A * sin(ph + o);
        float z = cos(ph + o);
        float d = abs(p.y - y);
        float w = 0.008 + 0.006 * (z * 0.5 + 0.5);
        vec3 sc = s == 0 ? c2.rgb : c3.rgb;
        col = mix(col, sc * (0.45 + 0.55 * (z * 0.5 + 0.5)), smoothstep(w, w - 0.003, d) * (0.5 + 0.5 * step(0.0, z)));
        col += sc * 0.004 / (d + 0.008) * 0.3;
    }
    float rung = fract(ph / (PI / 3.0));
    float rx = (floor(ph / (PI / 3.0)) + 0.5) * (PI / 3.0);
    float xr = (rx - T * 0.9) / 9.0;
    float y1 = A * sin(rx), y2 = A * sin(rx + PI);
    float dr = sdSeg(p, vec2(xr, y1), vec2(xr, y2));
    vec3 rc = mix(c2.rgb, c3.rgb, smoothstep(y1, y2, p.y));
    col = mix(col, rc * 0.7, smoothstep(0.004, 0.001, dr) * 0.8);
    col += vec3(1.0) * stars(q + vec2(T * 0.01, 0.0), 40.0, T) * 0.3;
    return col;
}

// ---------------------------------------------------------------- 22: aurora over a mountain lake
// a mountain ridge: sharp peaks (folded noise), height h, amplitude a
float ridge(float x, float s, float h, float a) {
    float v = 0.0, amp = 0.55, f = 1.6;
    for (int i = 0; i < 4; i++) { v += amp * (1.0 - abs(noise(vec2(x * f + s, s * 1.7)) * 2.0 - 1.0)); f *= 2.1; amp *= 0.45; }
    return h + a * (v - 0.55);
}
vec3 auroraSky(vec2 q, float T) {
    vec3 col = mix(c1.rgb, c0.rgb, smoothstep(-0.1, 0.5, q.y));
    col += vec3(1.0) * stars(q + 3.0, 70.0, T) * 0.55 * smoothstep(-0.05, 0.25, q.y);
    // curtains: bands along a wavy line, vertical rays, colour from green (low) to violet (high)
    float acc = 0.0;
    vec3 ac = vec3(0.0);
    for (int i = 0; i < 3; i++) {
        float fi = float(i);
        float base = 0.04 + 0.07 * fi + 0.05 * sin(q.x * (1.6 + fi * 0.7) + T * (0.07 + 0.03 * fi) + fi * 2.0);
        base += 0.03 * (fbm(vec2(q.x * 2.0 + fi * 7.0, T * 0.05)) - 0.5);
        float d = q.y - base;
        float rays = 0.55 + 0.45 * fbm(vec2(q.x * 24.0 + fi * 13.0, T * 0.25 + fi));
        // a soft lower hem (no hard line that reads as a hill), rays fading upwards
        float curtain = smoothstep(-0.06, 0.012, d) * smoothstep(-0.06, 0.0, d) * exp(-max(d, 0.0) * (7.0 - fi * 1.5)) * rays * rays;
        vec3 cc = mix(c2.rgb, c3.rgb, clamp(d * 5.0 + fi * 0.3, 0.0, 1.0));
        ac += cc * curtain * (0.85 - 0.2 * fi);
        acc += curtain;
    }
    col += ac * 0.9;
    return col;
}
vec3 sAuroraLake(vec2 q, float T) {
    float hz = -0.24;
    vec3 col;
    vec3 farc = mix(c0.rgb, c1.rgb, 0.55);
    if (q.y > hz) {
        col = auroraSky(q, T);
        // two mountain ranges, the far one hazy (lit by the aurora), the near one dark
        float far = ridge(q.x, 1.3, -0.08, 0.2);
        float near = ridge(q.x * 1.3 + 4.0, 7.1, -0.17, 0.12);
        col = mix(col, farc + c2.rgb * 0.05 * smoothstep(far - 0.12, far, q.y), smoothstep(far + AA, far - AA, q.y));
        col = mix(col, c0.rgb * 0.55, smoothstep(near + AA, near - AA, q.y));
    } else {
        // the lake mirrors the sky, rippled, darker with depth
        float d = hz - q.y;
        vec2 m = vec2(q.x + 0.004 * sin(q.y * 180.0 + T * 1.2) * (0.3 + d * 3.0), 2.0 * hz - q.y);
        vec3 refl = auroraSky(m, T);
        float far = ridge(m.x, 1.3, -0.08, 0.2);
        float near = ridge(m.x * 1.3 + 4.0, 7.1, -0.17, 0.12);
        if (m.y < far) refl = farc;
        if (m.y < near) refl = c0.rgb * 0.55;
        col = refl * (0.55 - 0.5 * d) + c0.rgb * 0.3;
        col += vec3(0.8, 0.9, 1.0) * 0.06 * smoothstep(0.004, 0.0, abs(q.y - hz + 0.002));
    }
    return col;
}

// ---------------------------------------------------------------- 23: liquid chrome (glossy flowing folds)
float chromeH(vec2 p, float T) {
    vec2 w = p + 0.35 * vec2(sin(p.y * 2.3 + T * 0.21), cos(p.x * 1.9 - T * 0.17));
    w += 0.18 * vec2(sin(w.y * 4.1 - T * 0.13), cos(w.x * 3.7 + T * 0.19));
    return sin(w.x * 3.0 + sin(w.y * 2.0)) * 0.5 + sin(w.y * 2.6 - w.x * 1.3 + T * 0.1) * 0.5;
}
vec3 sChrome(vec2 q, float T) {
    vec2 p = q * 2.2;
    float e = 0.004;
    float h = chromeH(p, T);
    vec2 g = vec2(chromeH(p + vec2(e, 0.0), T) - h, chromeH(p + vec2(0.0, e), T) - h) / e;
    vec3 n = normalize(vec3(-g * 0.35, 1.0));
    vec3 l = normalize(vec3(-0.4, 0.6, 0.7));
    float dif = clamp(dot(n, l), 0.0, 1.0);
    float spec = pow(clamp(dot(reflect(-l, n), vec3(0.0, 0.0, 1.0)), 0.0, 1.0), 24.0);
    float fres = pow(1.0 - n.z, 2.0);
    vec3 base = pal(clamp(0.5 + 0.5 * h, 0.0, 1.0));
    vec3 col = mix(c0.rgb, base, 0.25 + 0.6 * dif);
    col += mix(c3.rgb, vec3(1.0), 0.6) * spec * 0.55;
    col += c2.rgb * fres * 0.35;
    return col;
}

// ---------------------------------------------------------------- 24: neon city in the rain
float bldg(float x, float layer, out float id) {
    float w = 0.05 + 0.03 * layer;
    id = floor(x / w);
    float hgt = 0.1 + 0.32 * hash(vec2(id, layer * 7.0)) * (1.0 - 0.3 * layer);
    return hgt - 0.12 - 0.1 * layer;
}
vec3 cityLayer(vec2 q, float T, float layer, vec3 col) {
    float id;
    float x = q.x * (1.0 + 0.3 * layer) + layer * 3.7 + T * 0.003 * (2.0 - layer);
    float top = bldg(x, layer, id);
    if (q.y < top) {
        float k = layer / 2.0;
        vec3 wall = mix(c0.rgb * 1.4, c1.rgb * 0.6, 1.0 - k) * (0.6 + 0.4 * k);
        col = wall;
        // windows: a grid, some lit (warm or the neon tint), some flicker very slowly
        float w = 0.05 + 0.03 * layer;
        vec2 cell = vec2(fract(x / w) * 6.0, (top - q.y) * (70.0 - 15.0 * layer));
        vec2 ci = floor(cell);
        float lit = step(0.62, hash(ci + id * 13.0 + layer * 31.0 + floor(T * 0.02 + hash(ci + id) * 9.0)));
        float inwin = step(0.25, fract(cell.x)) * step(fract(cell.x), 0.8) * step(0.3, fract(cell.y)) * step(fract(cell.y), 0.8) * step(1.0, ci.y) * step(ci.x, 4.5) * step(0.5, ci.x);
        vec3 wc = hash(ci + id) > 0.7 ? c3.rgb : vec3(1.0, 0.82, 0.55);
        col += wc * lit * inwin * (0.55 - 0.15 * k);
        // a neon sign on some roofs
        float sign = step(0.8, hash(vec2(id, layer + 4.0)));
        float sy = top + 0.012;
        col += mix(c2.rgb, c3.rgb, hash(vec2(id, 2.0))) * sign * exp(-abs(q.y - top + 0.03) * 60.0) * 0.25;
    } else if (layer > 1.5) {
        // glow of the signs into the haze above the near layer
        col += mix(c2.rgb, c3.rgb, 0.5) * 0.04 * exp(-(q.y - top) * 8.0);
    }
    return col;
}
vec3 citySky(vec2 q, float T) {
    vec3 col = mix(c1.rgb * 0.9, c0.rgb, smoothstep(-0.2, 0.5, q.y));
    col += c2.rgb * 0.18 * exp(-(q.y + 0.1) * 4.0);
    for (int i = 0; i < 3; i++) col = cityLayer(q, T, float(i), col);
    return col;
}
vec3 sNeonCity(vec2 q, float T) {
    float st = -0.27;
    vec3 col;
    if (q.y > st) {
        col = citySky(q, T);
    } else {
        // the wet street: the city mirrored, smeared down, broken by ripples
        float d = st - q.y;
        vec2 m = vec2(q.x + 0.006 * sin(q.y * 140.0 + T * 2.0) + 0.004 * noise(vec2(q.x * 40.0, q.y * 400.0 - T)), 2.0 * st - q.y + d * d * 0.6);
        col = citySky(m, T) * (0.45 - d * 0.6) + c0.rgb * 0.4;
    }
    // rain: thin slanted streaks, a few brighter ones
    vec2 rp = vec2(q.x * 90.0 + q.y * 12.0, q.y * 6.0 + T * 3.5);
    float rid = hash(vec2(floor(rp.x), 3.0));
    float streak = smoothstep(0.08, 0.0, abs(fract(rp.x) - 0.5)) * step(0.85, fract(rp.y + rid * 7.0)) * step(0.55, rid);
    col += vec3(0.75, 0.85, 1.0) * streak * 0.12;
    return col;
}

// ---------------------------------------------------------------- 25: ringed planet
vec3 sPlanet(vec2 q, float T) {
    vec3 col = c0.rgb + vec3(1.0) * stars(q, 80.0, T) * 0.6 + c1.rgb * 0.15 * fbm(q * 2.0 + 3.0);
    vec2 pc = vec2(0.12, -0.04);
    float R = 0.24;
    vec2 p = q - pc;
    vec3 lightDir = normalize(vec3(-0.75, 0.45, 0.5));
    // the rings: a tilted flat ellipse; behind the planet first, in front after
    vec2 rp = rot(p, 0.32);
    float rr = length(vec2(rp.x, rp.y / 0.22));
    float ringBand = smoothstep(R * 1.32, R * 1.36, rr) * smoothstep(R * 2.25, R * 2.2, rr);
    float gaps = 0.55 + 0.45 * sin(rr * 150.0) * sin(rr * 61.0 + 1.0);
    gaps *= 1.0 - 0.85 * smoothstep(R * 1.83, R * 1.86, rr) * smoothstep(R * 1.93, R * 1.9, rr);
    vec3 ringc = mix(c2.rgb, c3.rgb, smoothstep(R * 1.4, R * 2.2, rr)) * gaps * ringBand;
    bool front = rp.y < 0.0;
    float dp = length(p);
    // rings behind
    // the planet's shadow on the rings: behind it, seen from the light
    vec2 L2 = normalize(lightDir.xy);
    float along = dot(p, L2);
    float perp = abs(p.x * L2.y - p.y * L2.x);
    float pshadow = 1.0 - 0.92 * smoothstep(0.02, -0.02, along) * smoothstep(R * 1.02, R * 0.9, perp);
    ringc *= pshadow;
    if (!front) col = mix(col, ringc * 0.9, ringBand * 0.85);
    // the planet: lit sphere with soft bands
    if (dp < R) {
        vec3 n = vec3(p / R, sqrt(max(0.0, 1.0 - dot(p, p) / (R * R))));
        float lat = rot(p, 0.32).y / R;
        float bands = fbm(vec2(lat * 7.0, T * 0.01)) * 0.6 + 0.4 * sin(lat * 18.0 + fbm(vec2(n.x * 3.0 + T * 0.02, lat * 4.0)) * 3.0);
        vec3 surf = mix(c2.rgb, c3.rgb, 0.5 + 0.5 * bands);
        float dif = clamp(dot(n, lightDir), 0.0, 1.0);
        // the rings' shadow on the planet
        float sh = 1.0 - 0.5 * smoothstep(0.022, 0.0, abs(rot(p, 0.32).y + 0.035)) * smoothstep(-0.2, 0.2, dif);
        vec3 pcol = surf * (0.04 + 1.05 * pow(dif, 0.8)) * sh;
        pcol += c3.rgb * 0.25 * pow(1.0 - n.z, 3.0) * dif;
        col = mix(col, pcol, smoothstep(R, R - AA * 1.5, dp));
    }
    col += c3.rgb * 0.12 * exp(-max(dp - R, 0.0) * 30.0) * step(R, dp) * clamp(dot(normalize(vec3(p, 0.0)), lightDir) + 0.3, 0.0, 1.0);
    // rings in front, the planet's shadow falls on them
    if (front && ringBand > 0.0) {
        col = mix(col, ringc, ringBand * 0.9);
    }
    return col;
}

// ---------------------------------------------------------------- 26: layered waves (soft hills of light)
vec3 sLayers(vec2 q, float T) {
    vec3 col = mix(c0.rgb, mix(c1.rgb, c0.rgb, 0.4), smoothstep(0.5, -0.5, q.y));
    col += c3.rgb * 0.12 * exp(-length(q - vec2(-0.3, 0.35)) * 2.5);
    for (int i = 0; i < 7; i++) {
        float fi = float(i);
        float k = fi / 6.0;
        float y0 = 0.28 - k * 0.62;
        float wv = y0 + 0.07 * sin(q.x * (1.6 + 0.4 * fi) + T * (0.08 + 0.02 * fi) + fi * 1.9)
                      + 0.035 * sin(q.x * (3.3 - 0.2 * fi) - T * (0.06 + 0.015 * fi) + fi * 0.7);
        float d = q.y - wv;
        if (d < 0.0) {
            vec3 lc = pal(clamp(0.15 + k * 0.85, 0.0, 1.0));
            lc = mix(lc, c0.rgb, 0.15 + 0.55 * (1.0 - k) * 0.6);
            // lit rim along the crest, shade going down
            float rim = exp(d * 90.0);
            float shade = 0.75 + 0.25 * exp(d * 6.0);
            col = lc * shade + mix(c3.rgb, vec3(1.0), 0.4) * rim * (0.18 + 0.12 * k);
        } else {
            // a soft shadow the layer casts on the one behind
            col *= 1.0 - 0.25 * exp(-d * 30.0) * step(0.5, fi);
        }
    }
    return col;
}

// ---------------------------------------------------------------- 27: the deep (jellyfish in light shafts)
vec3 sDeep(vec2 q, float T) {
    float hx = size.x / max(size.y, 1.0) * 0.5;
    vec3 col = mix(c0.rgb, c1.rgb * 0.6, smoothstep(-0.5, 0.65, q.y));
    // shafts of light from the surface
    vec2 lp = q - vec2(-0.25, 0.95);
    vec2 ld = lp / max(length(lp), 0.001);
    float sh = noise(vec2(ld.x * 14.0, T * 0.07)) * noise(vec2(ld.x * 37.0 + 4.0, T * 0.05 + 3.0));
    col += mix(c2.rgb, c1.rgb, 0.4) * sh * 0.55 * smoothstep(-0.45, 0.5, q.y);
    // marine snow
    col += c3.rgb * 0.30 * stars(q + vec2(T * 0.005, T * 0.011), 26.0, T * 0.5);
    col += c2.rgb * 0.18 * stars(q * 1.7 + vec2(-T * 0.004, T * 0.018), 30.0, T * 0.4);
    for (int i = 0; i < 9; i++) {
        float fi = float(i);
        float h = hash(vec2(fi * 3.7 + 1.0, 7.3));
        float z = fract(h * 7.7 + fi * 0.37);
        float sc = mix(0.045, 0.135, z);
        float yy = mod(h * 3.0 + fi * 0.19 + T * (0.010 + 0.016 * z), 1.55) - 0.62;
        float xx = (fract(h * 13.1 + fi * 0.618) - 0.5) * 1.8 * hx + 0.03 * sin(T * 0.2 + fi * 2.0);
        vec2 p = (q - vec2(xx, yy)) / sc;
        if (abs(p.x) > 2.2 || p.y > 1.5 || p.y < -3.8) continue;
        float ph = T * 1.2 + h * 20.0;
        p.x *= 1.0 + 0.13 * sin(ph);
        p.y -= 0.08 * cos(ph);
        float r = length(vec2(p.x, p.y * 1.25));
        float hem = smoothstep(-0.24 - 0.05 * cos(p.x * 13.0), -0.12, p.y);
        float dome = smoothstep(1.0, 0.92, r) * hem;
        float rim = exp(-abs(r - 0.96) * 9.0) * hem;
        float body = dome * (0.22 + 0.55 * r * r);
        body += dome * 0.16 * pow(abs(sin(atan(p.x, p.y + 0.45) * 7.0)), 6.0);
        float tent = 0.0;
        for (int k = 0; k < 5; k++) {
            float fk = float(k) - 2.0;
            float len = 2.1 + 1.1 * hash(vec2(fi, fk + 5.0));
            float dy = -p.y - 0.14;
            if (dy > 0.0 && dy < len) {
                float wx = fk * 0.33 + 0.11 * sin(dy * 3.2 - ph + fk * 1.7) * dy;
                tent += exp(-abs(p.x - wx) * 15.0) * (1.0 - dy / len);
            }
        }
        vec3 jc = mix(c2.rgb, c3.rgb, fract(h * 5.3));
        float dim = mix(0.5, 1.0, z);
        col += jc * (body + rim * 0.6 + tent * 0.4) * dim * 1.15;
        col += jc * 0.09 * dim * exp(-length(p) * 1.1);
    }
    return col;
}

// ---------------------------------------------------------------- 28: total eclipse (corona, a bead of light)
vec3 sEclipse(vec2 q, float T) {
    vec2 p = q - vec2(0.0, 0.07);
    float r = length(p);
    vec2 dir = p / max(r, 0.0001);
    float R = 0.155;
    vec3 col = c0.rgb + c1.rgb * 0.22 * fbm(q * 1.6 + 5.0) * smoothstep(0.9, 0.1, r);
    col += vec3(1.0) * stars(q + 2.0, 60.0, T) * 0.5 * smoothstep(R * 1.6, R * 4.0, r);
    // streamers: seamless around the disc (noise of the direction, not of the angle)
    float s1 = fbm(dir * 2.2 + vec2(T * 0.02, 0.0) + 3.0);
    float s2 = fbm(dir * 7.0 - vec2(0.0, T * 0.03) + s1 * 2.0);
    float fall = R / max(r, R);
    float cor = pow(fall, 2.4 - 1.5 * s1) * (0.45 + 1.0 * s2 * s2);
    col += mix(c2.rgb, c3.rgb, pow(fall, 3.0)) * cor * 0.95;
    col += c3.rgb * 1.1 * exp(-max(r - R, 0.0) * 55.0);
    // the bead: one point of the sun at the limb, creeping around it
    float ba = 0.9 + T * 0.02;
    float bd = length(p - vec2(cos(ba), sin(ba)) * R);
    col += vec3(1.0) * 0.9 * exp(-bd * 150.0) + c3.rgb * 0.30 * exp(-bd * 16.0);
    // the moon's disc, a breath of earthshine on it
    vec3 moon = c0.rgb * 0.35 + c1.rgb * 0.05 * fbm(p * 22.0 + 9.0);
    col = mix(col, moon, smoothstep(R + AA, R - AA, r));
    return col;
}

// ---------------------------------------------------------------- 29: sky lanterns over still water
vec3 lanternSky(vec2 q, float T, float hz) {
    vec3 col = mix(mix(c1.rgb, c2.rgb, 0.10), c0.rgb, smoothstep(hz, 0.6, q.y));
    col += vec3(1.0) * stars(q + 1.0, 64.0, T) * 0.45 * smoothstep(hz + 0.1, 0.4, q.y);
    float hx = size.x / max(size.y, 1.0) * 0.5;
    for (int i = 0; i < 22; i++) {
        float fi = float(i);
        float h = hash(vec2(fi * 2.3 + 0.7, 3.1));
        float z = fract(h * 9.1 + fi * 0.41);
        float sc = mix(0.011, 0.046, z * z);
        float yy = hz + 0.02 + mod(h * 2.0 + fi * 0.27 + T * (0.005 + 0.011 * z), 1.0) * 0.8;
        float xx = (fract(h * 17.3 + fi * 0.618) - 0.5) * 2.1 * hx + 0.025 * sin(T * 0.16 + fi * 1.3);
        vec2 p = (q - vec2(xx, yy)) / sc;
        if (dot(p, p) > 200.0) continue;
        p = rot(p, 0.08 * sin(T * 0.5 + fi));
        float d = max(abs(p.x) - (0.64 + 0.13 * p.y), abs(p.y) - 1.0);
        float body = smoothstep(0.09, -0.09, d);
        float fl = 0.86 + 0.14 * sin(T * 3.0 + h * 40.0) * sin(T * 1.7 + h * 9.0);
        vec3 lc = mix(c3.rgb, c2.rgb, clamp(0.5 + p.y * 0.55, 0.0, 1.0));
        float lit = 0.5 + 0.6 * exp(-length(p - vec2(0.0, -0.8)) * 1.4);
        float dim = mix(0.45, 1.0, z);
        col += lc * body * lit * fl * dim;
        col += c2.rgb * 0.34 * exp(-length(p) * 0.42) * fl * dim;
    }
    return col;
}
vec3 sLanterns(vec2 q, float T) {
    float hz = -0.2;
    vec3 col;
    if (q.y > hz) {
        col = lanternSky(q, T, hz);
        float hill = ridge(q.x * 0.7 + 2.0, 4.2, hz + 0.035, 0.07);
        col = mix(col, c0.rgb * 0.5, smoothstep(hill + AA, hill - AA, q.y));
    } else {
        float d = hz - q.y;
        vec2 m = vec2(q.x + 0.005 * sin(q.y * 170.0 + T * 1.3) * (0.3 + d * 4.0), 2.0 * hz - q.y);
        vec3 refl = lanternSky(m, T, hz);
        float hill = ridge(m.x * 0.7 + 2.0, 4.2, hz + 0.035, 0.07);
        if (m.y < hill) refl = c0.rgb * 0.5;
        col = refl * (0.78 - 0.8 * d) + c0.rgb * 0.2;
        col += c3.rgb * 0.05 * smoothstep(0.004, 0.0, abs(d - 0.002));
    }
    return col;
}

// ---------------------------------------------------------------- 30: sakura (a branch, the moon, petals)
float petals(vec2 q, float T, float sc, float seed) {
    vec2 g = q * sc + vec2(T * 0.16 + seed, T * 0.30);
    g.x += 0.35 * sin(g.y * 0.9 + seed);
    vec2 id = floor(g), f = fract(g) - 0.5;
    float h = hash(id + seed);
    if (h < 0.62) return 0.0;
    vec2 o = (hash2(id + seed * 3.1) - 0.5) * 0.5;
    float a = h * 40.0 + T * (0.6 + 1.4 * fract(h * 7.0));
    vec2 p = rot(f - o, a);
    p.y *= 1.5 + 1.1 * (0.5 + 0.5 * sin(a * 1.7));
    float d = length(p) - 0.085;
    d = max(d, 0.03 - length(p - vec2(0.098, 0.0)));
    float e = AA * sc * 1.5;
    return smoothstep(e, -e, d);
}
vec3 sSakura(vec2 q, float T) {
    float hx = size.x / max(size.y, 1.0) * 0.5;
    vec3 col = mix(c1.rgb, c0.rgb, smoothstep(-0.5, 0.5, q.y));
    col += vec3(1.0) * stars(q + 4.0, 60.0, T) * 0.35 * smoothstep(-0.1, 0.4, q.y);
    // the moon: soft maria, a wide halo
    vec2 mp = q - vec2(hx * 0.52, 0.17);
    float mr = length(mp), MR = 0.135;
    col += c3.rgb * 0.22 * exp(-max(mr - MR, 0.0) * 5.0) + c2.rgb * 0.10 * exp(-max(mr - MR, 0.0) * 1.8);
    vec3 moon = mix(c3.rgb, vec3(1.0), 0.35) * (0.78 + 0.22 * fbm(mp * 9.0 + 2.0));
    col = mix(col, moon, smoothstep(MR + AA, MR - AA, mr));
    // mist low down
    col += c2.rgb * 0.10 * fbm(vec2(q.x * 1.5 + T * 0.02, q.y * 5.0)) * smoothstep(0.0, -0.5, q.y);
    col += c2.rgb * 0.5 * petals(q, T * 0.6, 15.0, 11.0) * 0.45;
    // the branch from the top left corner, swaying a little
    vec2 b = q + vec2(0.004 * sin(T * 0.6), 0.003 * sin(T * 0.8 + 1.0));
    float bd = 1.0;
    vec2 a0 = vec2(-hx - 0.02, 0.40);
    for (int i = 0; i < 6; i++) {
        float fi = float(i);
        vec2 a1 = a0 + vec2(0.17, -0.012 - 0.022 * fi + 0.035 * sin(fi * 2.3));
        bd = min(bd, sdSeg(b, a0, a1) - (0.013 - 0.0018 * fi));
        // a twig up or down from every joint
        vec2 tw = a1 + vec2(0.10, (mod(fi, 2.0) < 0.5 ? 0.085 : -0.075) * (1.0 - 0.1 * fi));
        bd = min(bd, sdSeg(b, a1, tw) - 0.0045);
        a0 = a1;
    }
    col = mix(col, c0.rgb * 0.45, fill(bd));
    // blossoms along it: five-petal flowers, lighter hearts
    for (int i = 0; i < 40; i++) {
        float fi = float(i);
        vec2 hh = hash2(vec2(fi * 1.7, 4.4));
        float along = hh.x * 1.12;
        float seg = along / 0.17;
        float by = 0.40 - 0.012 * seg - 0.011 * seg * (seg - 1.0) + (hh.y - 0.5) * 0.15;
        vec2 fp = b - vec2(-hx - 0.02 + along, by);
        float fr = length(fp);
        if (fr > 0.05) continue;
        float fa = atan(fp.y, fp.x) + fi;
        float rad = (0.019 + 0.013 * fract(hh.y * 9.0)) * (0.78 + 0.22 * cos(fa * 5.0));
        float fl = smoothstep(rad + AA, rad - AA, fr);
        vec3 fc = mix(mix(c3.rgb, vec3(1.0), 0.3), c2.rgb, smoothstep(0.0, rad, fr));
        col = mix(col, fc, fl * 0.95);
        col += c2.rgb * 0.05 * exp(-fr * 40.0);
    }
    // petals in front
    col = mix(col, mix(c2.rgb, c3.rgb, 0.35), petals(q, T, 10.0, 3.0) * 0.9);
    col = mix(col, mix(c2.rgb, c3.rgb, 0.6), petals(q + 0.3, T * 1.25, 6.0, 7.0) * 0.8);
    return col;
}

// ---------------------------------------------------------------- 31: crystal (a low-poly sheet, slowly breathing)
float cryH(vec2 v, float T) { return noise(rot(v, 0.6) * 0.55 + T * 0.06) + 0.6 * noise(rot(v, 2.1) * 1.7 - T * 0.05 + 9.0); }
vec3 cryP(vec2 v, float T) { return vec3(v.x + v.y * 0.5, v.y * 0.8660254, cryH(v, T) * 0.7); }
vec3 sCrystal(vec2 q, float T) {
    vec2 p = q * 5.5 + vec2(T * 0.03, T * 0.012);
    vec2 s = vec2(p.x - p.y * 0.5773503, p.y * 1.1547005);
    vec2 id = floor(s), f = fract(s);
    float lower = step(f.x + f.y, 1.0);
    vec3 A = cryP(id + vec2(1.0 - lower), T);
    vec3 B = cryP(id + vec2(1.0, 0.0), T);
    vec3 C = cryP(id + vec2(0.0, 1.0), T);
    vec3 n = normalize(cross(B - A, C - A));
    if (n.z < 0.0) n = -n;
    vec3 L = normalize(vec3(cos(T * 0.07), sin(T * 0.07), 0.85));
    float dif = clamp(dot(n, L), 0.0, 1.0);
    float hm = clamp((A.z + B.z + C.z) / 3.36, 0.0, 1.0);
    float lit = smoothstep(0.45, 1.0, dif);
    vec3 col = mix(c0.rgb, pal(clamp(hm * 1.3 - 0.15, 0.0, 1.0)), 0.10 + 0.9 * lit * lit);
    float spec = pow(clamp(reflect(-L, n).z, 0.0, 1.0), 40.0);
    col += mix(c3.rgb, vec3(1.0), 0.4) * spec * 0.45;
    float e = min(min(f.x, f.y), abs(1.0 - f.x - f.y));
    col += c3.rgb * 0.10 * smoothstep(0.035, 0.0, e);
    return col;
}

// ---------------------------------------------------------------- 32: night train over a viaduct, a lake below
vec3 trainAbove(vec2 q, float T, float hx, float hz) {
    vec3 col = mix(c1.rgb, c0.rgb, smoothstep(-0.12, 0.55, q.y));
    col += vec3(1.0) * stars(q + 2.0, 75.0, T) * 0.55 * smoothstep(0.0, 0.35, q.y);
    vec2 mp = q - vec2(-hx * 0.55, 0.3);
    float mr = length(mp);
    col += c3.rgb * (0.16 * exp(-mr * 6.0) + 0.06 * exp(-mr * 1.8));
    col = mix(col, mix(c3.rgb, vec3(1.0), 0.5) * (0.85 + 0.15 * fbm(mp * 30.0)), smoothstep(0.042 + AA, 0.042 - AA, mr));
    // mountains: a far snowy range, nearer forested hills with a few village lights
    float m1 = ridge(q.x * 0.9 + 3.0, 2.0, 0.08, 0.42);
    float snow = smoothstep(m1 - 0.06, m1 - 0.005, q.y) * smoothstep(0.0, 0.12, m1);
    col = mix(col, mix(mix(c1.rgb, c0.rgb, 0.2) * 1.1, mix(c3.rgb, vec3(1.0), 0.6) * 0.3, snow * 0.45), smoothstep(m1 + AA, m1 - AA, q.y));
    float m2 = ridge(q.x * 1.3 + 9.0, 5.0, -0.02, 0.16);
    col = mix(col, mix(c0.rgb, c1.rgb, 0.35), smoothstep(m2 + AA, m2 - AA, q.y));
    if (q.y < m2 && q.y > hz) {
        vec2 vg = vec2(q.x * 110.0, q.y * 110.0);
        float vh = hash(floor(vg));
        col += vec3(1.0, 0.78, 0.45) * 0.7 * step(0.993, vh) * smoothstep(0.3, 0.0, length(fract(vg) - 0.5));
    }
    col = mix(col, mix(c1.rgb, c0.rgb, 0.5) * 0.9, smoothstep(0.04, 0.0, q.y - hz) * 0.5);
    // the viaduct: a deck on stone arches
    float deck = -0.06;
    if (q.y < deck && q.y > hz) {
        float px = mod(q.x + 0.08, 0.16) - 0.08;
        float hole = max(step(length(vec2(px, (q.y + 0.125) * 1.0)), 0.058), step(abs(px), 0.058) * step(q.y, -0.125));
        hole *= step(q.y, deck - 0.012);
        vec3 st = (c0.rgb * 0.6 + c1.rgb * 0.16) * (0.85 + 0.15 * noise(q * vec2(220.0, 260.0))) + c3.rgb * 0.12 * smoothstep(deck - 0.006, deck, q.y);
        col = mix(col, st, 1.0 - hole);
    }
    // the train: a locomotive and seven cars, lit windows, a headlight
    float L = 0.125;
    float span = 2.0 * hx + 8.0 * L + 0.4;
    float head = mod(T * 0.055, span) - hx - 0.2;
    float u = head - q.x;
    float ty = q.y - deck;
    if (u > 0.0 && u < 8.0 * L && ty > 0.0 && ty < 0.034) {
        float ci = floor(u / L);
        float f = u - ci * L;
        float body = step(0.005, f) * step(f, L - 0.002);
        if (ci < 0.5) body *= step(ty, 0.034 - max(0.026 - f, 0.0) * 0.9);
        body *= step(ty, 0.031 + 0.003 * step(0.5, ci) * smoothstep(0.006, 0.012, f) * smoothstep(L - 0.004, L - 0.01, f));
        vec3 bc = mix(c0.rgb, c1.rgb, 0.5) * 0.8 + c3.rgb * 0.06 * smoothstep(0.02, 0.03, ty);
        float wx = fract((f - 0.012) / 0.016);
        float wl = step(0.012, f) * step(f, L - 0.012) * step(0.13, wx) * step(wx, 0.87) * step(0.012, ty) * step(ty, 0.022) * step(0.5, ci);
        float on = step(0.15, hash(vec2(ci, floor((f - 0.012) / 0.016))));
        bc = mix(bc, mix(c3.rgb, vec3(1.0, 0.95, 0.8), 0.4) * 1.1, wl * on);
        if (ci < 0.5) bc = mix(bc, c2.rgb * 0.9, step(0.006, f) * step(f, 0.02) * step(0.014, ty) * step(ty, 0.024));
        col = mix(col, bc, body);
    }
    // window light spilling on the viaduct below, the headlight beam ahead
    float tlit = smoothstep(0.0, 0.01, u - L) * smoothstep(8.0 * L, 8.0 * L - 0.01, u);
    col += c3.rgb * 0.12 * tlit * exp(-max(deck - q.y, 0.0) * 60.0) * step(q.y, deck);
    float d = q.x - head;
    if (d > 0.0) col += mix(c3.rgb, vec3(1.0), 0.6) * 0.45 * exp(-abs(q.y - deck - 0.012) / (0.003 + d * 0.09)) * exp(-d * 3.5);
    col += vec3(1.0) * 0.8 * exp(-length(q - vec2(head, deck + 0.012)) * 400.0);
    return col;
}
vec3 sTrain(vec2 q, float T) {
    float hx = size.x / max(size.y, 1.0) * 0.5;
    float hz = -0.2;
    vec3 col;
    if (q.y > hz) {
        col = trainAbove(q, T, hx, hz);
    } else {
        float d = hz - q.y;
        vec2 m = vec2(q.x + 0.005 * sin(q.y * 160.0 + T * 1.2) * (0.3 + d * 4.0), 2.0 * hz - q.y);
        col = trainAbove(m, T, hx, hz) * (0.62 - 0.7 * d) + c0.rgb * 0.22;
        // the moon's path on the water
        float mx = -hx * 0.55;
        float glit = step(0.86, hash(floor(vec2(q.x * 150.0, q.y * 300.0 + T * 3.0)))) * exp(-abs(q.x - mx) * (14.0 + 30.0 * d));
        col += mix(c3.rgb, vec3(1.0), 0.6) * glit * 0.5;
    }
    // reeds in front, bending a little
    float rx = q.x * 140.0;
    float rid = floor(rx);
    float rh = hash(vec2(rid, 8.0));
    float top = -0.5 + 0.03 + 0.07 * rh * smoothstep(0.3, 0.9, abs(q.x / hx));
    float bend = 0.4 * (q.y + 0.5) * sin(T * 0.8 + rid * 0.3) * 0.1;
    float blade = step(abs(fract(rx + bend * 140.0) - 0.5), 0.18 * (1.0 - (q.y + 0.5) / max(top + 0.5, 0.001)));
    col = mix(col, c0.rgb * 0.4, blade * step(q.y, top));
    return col;
}

// ---------------------------------------------------------------- 33: floating islands at dusk, waterfalls into the clouds
vec3 isleSky(vec2 q, float T, float hx) {
    vec3 col = mix(c2.rgb, c1.rgb, smoothstep(-0.25, 0.15, q.y));
    col = mix(col, c0.rgb, smoothstep(0.1, 0.55, q.y));
    vec2 sp = q - vec2(hx * 0.35, -0.1);
    col += c3.rgb * (0.5 * exp(-length(sp) * 7.0) + 0.25 * exp(-length(sp * vec2(0.4, 2.0)) * 3.0));
    col = mix(col, mix(c3.rgb, vec3(1.0), 0.5), smoothstep(0.05 + AA, 0.05 - AA, length(sp)) * 0.9);
    // thin high clouds
    float hc = fbm(vec2(q.x * 1.5 + T * 0.01, q.y * 7.0));
    col += c3.rgb * 0.12 * smoothstep(0.5, 0.8, hc) * smoothstep(0.0, 0.3, q.y) * smoothstep(0.6, 0.3, q.y);
    return col;
}
vec4 island(vec2 q, vec2 c, float s, float seed, float T) {
    vec2 p = (q - c) / s;
    if (abs(p.x) > 1.6 || p.y > 0.9 || p.y < -4.0) return vec4(0.0);
    float top = 0.06 * (1.0 - p.x * p.x) + 0.03 * (noise(vec2(p.x * 4.0, seed)) - 0.5);
    float bot = -1.1 * pow(max(1.0 - pow(abs(p.x), 1.4), 0.0), 0.8) - 0.25 * noise(vec2(p.x * 5.0, seed + 3.0)) - 0.05;
    float w = 1.0 - smoothstep(0.98, 1.0, abs(p.x));
    float e = 1.5 * AA / s;
    float body = smoothstep(top + e, top - e, p.y) * smoothstep(bot - e, bot + e, p.y) * step(abs(p.x), 1.0);
    vec3 rock = mix(vec3(0.24, 0.2, 0.24), vec3(0.42, 0.33, 0.3), smoothstep(-0.6, 0.6, p.x)) * (0.85 + 0.15 * sin(p.y * 18.0 + noise(p * 3.0) * 4.0));
    rock *= 0.6 + 0.4 * smoothstep(bot, 0.0, p.y);
    float grass = smoothstep(top - 0.12, top - 0.07, p.y);
    vec3 col = mix(rock, vec3(0.28, 0.5, 0.34) * (0.8 + 0.3 * smoothstep(-0.8, 0.8, p.x)), grass);
    float a = body;
    // a tree: trunk and three round crowns
    vec2 tp = p - vec2(0.35, top);
    float tr = step(abs(tp.x), 0.025) * step(0.0, tp.y) * step(tp.y, 0.3);
    float cr = min(min(length(tp - vec2(0.0, 0.42)) - 0.2, length(tp - vec2(-0.14, 0.3)) - 0.15), length(tp - vec2(0.14, 0.32)) - 0.14);
    float crown = smoothstep(e, -e, cr);
    col = mix(col, vec3(0.2, 0.13, 0.1), tr);
    col = mix(col, vec3(0.22, 0.45, 0.32) * (0.75 + 0.35 * smoothstep(-0.2, 0.25, tp.x + tp.y * 0.5)), crown);
    a = max(a, max(tr, crown));
    // a waterfall off the left edge, into mist
    vec2 wp = p - vec2(-0.62, top);
    if (wp.y < 0.0) {
        float wd = abs(wp.x + 0.02 * sin(wp.y * 3.0)) - 0.09 - wp.y * -0.03;
        float fallv = smoothstep(e, -e, wd) * smoothstep(-3.5, -0.5, wp.y);
        float streak = 0.6 + 0.4 * noise(vec2(wp.x * 40.0, wp.y * 6.0 + T * 3.0));
        vec3 wc = mix(vec3(0.85, 0.92, 1.0), c3.rgb, 0.3) * streak * 1.15;
        float front = max(fallv * (1.0 - body), fallv * step(p.y, bot + 0.02));
        col = mix(col, wc, max(fallv * (1.0 - body), 0.0));
        a = max(a, fallv * 0.85);
        a = max(a, 0.0);
        float mist = exp(-length((wp - vec2(0.0, -3.4)) * vec2(1.0, 1.6)) * 2.0) * 0.5;
        col = mix(col, vec3(0.9), mist * (1.0 - a));
        a = max(a, mist);
    }
    return vec4(col, a);
}
vec3 sIslands(vec2 q, float T) {
    float hx = size.x / max(size.y, 1.0) * 0.5;
    vec3 col = isleSky(q, T, hx);
    vec3 skyAt = col;
    // the sea of clouds below
    float cy = -0.2 + 0.02 * sin(q.x * 3.0 + T * 0.05);
    float cl = fbm(vec2(q.x * 2.5 + T * 0.012, q.y * 6.0));
    float sea = smoothstep(cy + 0.01, cy - 0.015, q.y - 0.07 * cl);
    float puff = fbm(vec2(q.x * 7.0 + T * 0.02, q.y * 14.0));
    vec3 seaC = mix(mix(c1.rgb, c0.rgb, 0.3), mix(c3.rgb, vec3(1.0), 0.45), smoothstep(0.45, 0.75, puff) * smoothstep(cy - 0.3, cy, q.y));
    seaC += c3.rgb * 0.25 * exp(-abs(q.x - hx * 0.35) * 3.0) * smoothstep(cy - 0.15, cy, q.y);
    // islands: far and hazy first, then near
    for (int i = 0; i < 6; i++) {
        float fi = float(i);
        float near = step(2.5, fi);
        float h = hash(vec2(fi, 6.6));
        float s = near > 0.5 ? 0.1 + 0.05 * fract(h * 3.0) : 0.03 + 0.02 * fract(h * 3.0);
        vec2 c = vec2((fract(h * 7.7 + fi * 0.37) - 0.5) * 1.7 * hx, (near > 0.5 ? -0.02 : 0.08) + 0.12 * fract(h * 5.1) + 0.012 * sin(T * 0.35 + fi * 2.0));
        if (i == 4) c.x = -hx * 0.42;
        if (i == 5) c.x = hx * 0.05;
        if (i == 3) c.x = hx * 0.6;
        vec4 isl = island(q, c, s, fi * 3.1, T);
        vec3 ic = isl.rgb * mix(vec3(1.0), c3.rgb * 1.3, 0.25);
        ic = mix(ic, skyAt, near > 0.5 ? 0.12 : 0.55);
        col = mix(col, ic, isl.a);
        if (i == 2) col = mix(col, seaC, sea);
    }
    // birds: a small flock crossing slowly
    for (int i = 0; i < 7; i++) {
        float fi = float(i);
        vec2 bp = vec2(mod(T * 0.025 + fi * 0.035, 2.0 * hx + 0.4) - hx - 0.2 - fi * 0.01, 0.22 + 0.02 * sin(fi * 2.3) + 0.01 * fi);
        vec2 p = (q - bp) * 420.0;
        float flap = sin(T * 6.0 + fi * 1.7) * 0.6;
        float wing = abs(p.y - abs(p.x) * flap * 0.8) - 0.6;
        col = mix(col, c0.rgb * 0.9, smoothstep(0.9, 0.0, wing) * step(abs(p.x), 4.0) * 0.6);
    }
    return col;
}

void main() {
    vec2 uv = qt_TexCoord0;
    float asp = size.x / max(size.y, 1.0);
    vec2 q = vec2((uv.x - 0.5) * asp, 0.5 - uv.y);
    AA = 1.0 / max(size.y, 1.0);
    float T = time;
    float e = opt.w;
    int m = int(mode + 0.5);
    vec3 col;
    if (m == 0) col = sWarp(q, T);
    else if (m == 1) col = sTunnel(q, T);
    else if (m == 2) col = sCode(uv, T);
    else if (m == 3) col = sPlasma(q, T);
    else if (m == 4) col = sStorm(q, T);
    else if (m == 5) col = sFire(q, T);
    else if (m == 6) col = sFireworks(q, T);
    else if (m == 7) col = sGalaxy(q, T);
    else if (m == 8) col = sHole(q, T);
    else if (m == 9) col = sOcean(q, T);
    else if (m == 10) col = sKaleido(q, T);
    else if (m == 11) col = sPlexus(q, T);
    else if (m == 12) col = sEq(q, T, e, asp);
    else if (m == 13) col = sOrbits(q, T);
    else if (m == 14) col = sBubbles(q, T);
    else if (m == 15) col = sMeteors(q, T);
    else if (m == 16) col = sMeadow(q, T);
    else if (m == 17) col = sHighway(q, T);
    else if (m == 18) col = sVortex(q, T);
    else if (m == 19) col = sRibbons(q, T);
    else if (m == 20) col = sGlobe(q, T);
    else if (m == 21) col = sDNA(q, T);
    else if (m == 22) col = sAuroraLake(q, T);
    else if (m == 23) col = sChrome(q, T);
    else if (m == 24) col = sNeonCity(q, T);
    else if (m == 25) col = sPlanet(q, T);
    else if (m == 26) col = sLayers(q, T);
    else if (m == 27) col = sDeep(q, T);
    else if (m == 28) col = sEclipse(q, T);
    else if (m == 29) col = sLanterns(q, T);
    else if (m == 30) col = sSakura(q, T);
    else if (m == 31) col = sCrystal(q, T);
    else if (m == 32) col = sTrain(q, T);
    else col = sIslands(q, T);

    col *= 1.0 + 0.1 * e;
    vec2 p = vec2(q.x / asp, q.y);
    col *= mix(1.0, 1.0 - 1.2 * dot(p, p), opt.y);
    col *= opt.z;
    // fixed sub-LSB dither: dark gradients don't band
    col += (hash(gl_FragCoord.xy) + hash(gl_FragCoord.xy + 17.3) - 1.0) / 255.0;
    fragColor = vec4(max(col, 0.0), 1.0) * qt_Opacity;
}
