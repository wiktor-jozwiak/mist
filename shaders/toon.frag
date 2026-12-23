#version 440
// Fairy tales (presets with shader: "toon"): storybook scenes, painted with light, haze and texture instead of
// flat shapes. Same uniform block and helpers as scenic.frag.
// Coordinates: q with y UP, height = 1, x = +-aspect / 2; T = seconds (tempo-scaled).
// mode 0 castle above the clouds, 1 whale in the clouds, 2 fox under the aurora, 3 mushroom village,
// 4 balloons over the valley, 5 lighthouse, 6 cat over the old town, 7 koi pond, 8 owl and the moon,
// 9 floating islands. c0 = shadow, c1..c3 = towards the light. opt = stars, vignette, brightness, music energy.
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
float ASP = 1.78;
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
float fbm3(vec2 p) {
    float v = 0.0, a = 0.5;
    mat2 m = mat2(1.6, 1.2, -1.2, 1.6);
    for (int i = 0; i < 3; i++) { v += a * noise(p); p = m * p; a *= 0.5; }
    return v / 0.875;
}
// rounded heaps: cumulus tops
float billow(vec2 p) {
    float v = 0.0, a = 0.5;
    mat2 m = mat2(1.6, 1.2, -1.2, 1.6);
    for (int i = 0; i < 5; i++) { float n = noise(p) * 2.0 - 1.0; v += a * (1.0 - n * n); p = m * p; a *= 0.5; }
    return v;
}
vec2 rot(vec2 p, float a) { float c = cos(a), s = sin(a); return vec2(c * p.x - s * p.y, s * p.x + c * p.y); }
float fill(float d) { return smoothstep(AA, -AA, d); }
float box(vec2 p, vec2 b) { vec2 d = abs(p) - b; return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0); }
float gauss(float x, float w) { return exp(-x * x / (w * w)); }

// round stars, most of them faint, a few bright ones with a halo
vec3 starLayer(vec2 q, float sc, float dens, float t) {
    vec2 g = q * sc, id = floor(g), f = fract(g) - 0.5;
    float h = hash(id + 7.7);
    if (h > dens) return vec3(0.0);
    vec2 o = (hash2(id) - 0.5) * 0.7;
    float mag = pow(hash(id + 3.1), 5.0);
    float d = length(f - o) / sc;
    float r = max(AA * 0.8, 0.0007 + 0.0012 * mag);
    float tw = 0.75 + 0.25 * sin(t * (0.6 + 1.8 * hash(id + 5.0)) + h * 400.0);
    float b = exp(-d * d / (r * r)) * (0.22 + 0.9 * mag) + mag * mag * 0.0000045 / (d * d + 0.00002) * smoothstep(0.5, 0.2, length(f - o));
    vec3 tint = mix(vec3(1.0, 0.82, 0.66), vec3(0.72, 0.84, 1.0), hash(id + 11.0));
    return tint * b * tw;
}
vec3 starField(vec2 q, float t) { return starLayer(q, 15.0, 0.5, t) + 0.8 * starLayer(q + 3.7, 34.0, 0.32, t) + 0.5 * starLayer(q + 9.1, 70.0, 0.25, t); }

// a mountain skyline: pointed summits, finer teeth
float peaks(float x, float seed, float f, float a) {
    float v = 0.0, k = 1.0;
    x = x * f + seed * 17.3;
    for (int i = 0; i < 6; i++) {
        float n = noise(vec2(x, seed + float(i) * 3.1));
        v += k * (1.0 - abs(n * 2.0 - 1.0));
        x *= 2.03; k *= 0.46;
    }
    return a * (v / 1.84);
}

// one spruce: p from the foot, H height; < 0 inside
float spruce(vec2 p, float H, float seed) {
    float y = p.y / H;
    if (y < -0.05 || y > 1.02 || abs(p.x) > H * 0.24) return 1.0;
    float tier = fract(y * 8.0 + 0.15 * seed);
    float w = H * 0.21 * pow(max(1.0 - y, 0.0), 0.85) * (0.52 + 0.48 * (1.0 - tier));
    w += H * 0.012 * (noise(vec2(p.x * 90.0 / H * 0.2, p.y * 60.0 / H * 0.3) + seed) - 0.5);
    float d = abs(p.x) - w;
    if (y < 0.07) d = abs(p.x) - H * 0.014;
    return d * 0.8;
}
// a row of spruces on the line ground(x); returns the distance to the nearest
float spruceRow(vec2 q, float gy, float cell, float H, float seed) {
    if (q.y > gy + H * 1.2 || q.y < gy - H * 0.07 - 0.005) return 1.0;
    float d = 1.0, c = floor(q.x / cell);
    for (int k = -1; k <= 1; k++) {
        float id = c + float(k);
        float r = hash(vec2(id, seed)), r2 = hash(vec2(id, seed + 4.0));
        float cx = (id + 0.5 + (r - 0.5) * 0.8) * cell;
        d = min(d, spruce(q - vec2(cx, gy - 0.004), H * (0.55 + 0.6 * r2), r * 9.0));
    }
    return d;
}

vec3 snowFall(vec3 col, vec2 q, float T, vec3 tint, float k) {
    for (int i = 0; i < 6; i++) {
        float z = float(i), sc = 26.0 - z * 3.7;
        vec2 p = q * sc;
        p.y += T * (1.0 + 0.16 * z);
        p.x += sin(T * 0.22 + z * 1.7 + q.y * 2.0) * 0.6 + z * 5.3;
        vec2 id = floor(p), f = fract(p) - 0.5;
        float h = hash(id + z * 31.0);
        if (h > 0.42 - 0.05 * z) continue;
        vec2 o = (hash2(id + z) - 0.5) * 0.6;
        o.x += 0.12 * sin(T * (0.7 + h) + h * 70.0);
        float r = 0.030 + 0.035 * hash(id + 8.0);
        float soft = 0.025 + 0.018 * z;
        col += tint * smoothstep(r + soft, r - soft, length(f - o)) * (0.16 + 0.05 * z) * k;
    }
    return col;
}

// the same row with a clearing: trees shrink towards cx0, none within r0 of it
float spruceClear(vec2 q, float gy, float cell, float H, float seed, float cx0, float r0, float r1) {
    if (q.y > gy + H * 1.2 || q.y < gy - H * 0.07 - 0.005) return 1.0;
    float d = 1.0, c = floor(q.x / cell);
    for (int k = -1; k <= 1; k++) {
        float id = c + float(k), r = hash(vec2(id, seed)), r2 = hash(vec2(id, seed + 4.0));
        float cx = (id + 0.5 + (r - 0.5) * 0.8) * cell, a = abs(cx - cx0);
        if (a < r0) continue;
        d = min(d, spruce(q - vec2(cx, gy - 0.004), H * (0.55 + 0.6 * r2) * mix(0.45, 1.0, smoothstep(r0, r1, a)), r * 9.0));
    }
    return d;
}
float ell(vec2 p, vec2 r) { float k0 = length(p / r), k1 = length(p / (r * r)); return k0 * (k0 - 1.0) / max(k1, 1e-4); }
// a capsule from a (radius ra) to b (radius rb)
float tcap(vec2 p, vec2 a, vec2 b, float ra, float rb) {
    vec2 pa = p - a, ba = b - a;
    float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h) - mix(ra, rb, h);
}
float smin(float a, float b, float k) { float h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0); return mix(b, a, h) - k * h * (1.0 - h); }
void lay(inout vec3 col, vec3 c, float d) { col = mix(col, c, fill(d)); }
const vec3 WARM = vec3(1.0, 0.66, 0.30);

// the moon: maria, a soft limb, its glow
vec3 moonAt(vec3 col, vec2 p, float R, vec3 tint) {
    float d = length(p);
    col += tint * (0.34 * exp(-max(d - R, 0.0) * 7.0 / (R * 8.0)) + 0.13 * exp(-max(d - R, 0.0) * 2.4));
    if (d > R) return col;
    vec2 u = p / R;
    float m = fbm(u * 1.7 + 4.0), cr = fbm(u * 7.0 + 9.0);
    float lum = 0.98 - 0.42 * smoothstep(0.42, 0.66, m) - 0.16 * (cr - 0.4);
    lum *= 0.80 + 0.20 * sqrt(max(1.0 - dot(u, u), 0.0));
    return mix(col, tint * lum * 1.05, smoothstep(R, R - AA * 2.0, d));
}

// a sea of cloud from hz down: lit crowns, dark folds, a bright lining towards the light at sp
vec3 cloudSea(vec3 col, vec2 q, float T, float hz, vec2 sp, vec3 sh0, vec3 sh1, vec3 hi0, vec3 glow, int from, int to, float seed) {
    // the nearest bank that surely covers this height hides the ones behind it
    int s = from;
    for (int i = from; i < to; i++) { float z = float(i) / 7.0; if (q.y < hz - 0.032 - 0.44 * pow(z, 1.35) - 0.62 * (0.045 + 0.17 * z)) s = i; }
    for (int i = s; i < to; i++) {
        float z = float(i) / 7.0;
        float f = 6.2 - 4.6 * z, base = hz - 0.012 - 0.44 * pow(z, 1.35), A = 0.045 + 0.17 * z;
        if (q.y > base + A * 1.15) continue;
        float X = q.x * f + float(i) * 11.3 + seed + T * (0.006 + 0.018 * z);
        vec2 cp = vec2(X, (q.y - base) * f), off = vec2(0.0, float(i) * 3.0 - T * 0.006);
        float n = billow(cp * vec2(1.15, 1.35) + off);
        float top = base + A * ((noise(vec2(X * 0.55, float(i))) * 1.25 - 0.25) * 0.75 + (n - 0.62) * 1.15);
        vec2 ld = normalize(vec2(sp.x - q.x, max(sp.y - q.y, 0.25)));
        float n2 = billow((cp + ld * 0.10) * vec2(1.15, 1.35) + off);
        float dt = top - q.y;
        float lit = clamp(0.46 + (n - n2) * 2.6 + 0.42 * exp(-max(dt, 0.0) / (0.30 * A)) - 0.30 * smoothstep(0.0, A * 1.6, dt), 0.0, 1.0);
        float near = exp(-abs(q.x - sp.x) * 1.5);
        vec3 cc = mix(mix(sh0, sh1, z), mix(hi0, glow, 0.45 * near), lit);
        cc = mix(cc, hi0, 0.40 * (1.0 - z) * (1.0 - z));
        float soft = 0.003 + 0.010 * z;
        col = mix(col, cc, smoothstep(-soft, soft, dt));
        col += glow * near * 0.24 * exp(-abs(dt - soft) / (0.0035 + 0.004 * z)) * (1.0 - 0.5 * z) * step(-soft * 2.0, dt);
    }
    return col;
}
// rock: ridges running down, lit from the side
float rockTex(vec2 p) { return 0.55 * (1.0 - abs(fbm(p * vec2(1.0, 0.45)) * 2.0 - 1.0)) + 0.45 * fbm(p * 2.7 + 5.0); }
vec3 birds(vec3 col, vec2 q, float T, vec2 at, vec3 tint) {
    if (abs(q.y - at.y - 0.04) > 0.08) return col;
    for (int i = 0; i < 7; i++) {
        vec2 h = hash2(vec2(float(i), 6.0));
        vec2 p = q - at - vec2(mod(T * 0.010, ASP + 0.6) - 0.3 + h.x * 0.18, h.y * 0.08 + 0.01 * sin(T * 0.3 + h.x * 9.0));
        float s = 0.0065 + 0.004 * h.y, x = abs(p.x) / s;
        float f = 0.50 * sin(T * 3.0 + h.x * 20.0) + 0.25;
        float b = abs(p.y / s - x * f + x * x * 0.30) * s - 0.0009 * (1.2 - x);
        col = mix(col, tint, smoothstep(AA, -AA, b) * step(x, 1.0) * 0.85);
    }
    return col;
}

// ---------------------------------------------------------------- 0: castle above the clouds
// p from the foot, w half width, h wall, r roof; lx = where the light comes from (-1..1)
void tower(inout vec3 col, vec2 p, float w, float h, float r, float seed, float haze, vec3 hz, float T) {
    if (abs(p.x) > w * 2.2 || p.y < -0.02 || p.y > h + r + 0.05) return;
    float x = p.x / w;
    float s = clamp(0.42 + 0.52 * x, 0.0, 1.0);
    vec3 stone = mix(c1.rgb * 0.62 + 0.02, mix(c3.rgb, vec3(1.0, 0.90, 0.78), 0.35) * 0.86, s * s);
    // courses of stone
    float row = floor(p.y / 0.0052);
    vec2 br = vec2(fract(p.x / 0.0095 + 0.5 * mod(row, 2.0)), fract(p.y / 0.0052));
    stone *= 0.86 + 0.14 * smoothstep(0.0, 0.18, min(br.x, br.y)) + 0.16 * (hash(vec2(floor(p.x / 0.0095 + 0.5 * mod(row, 2.0)), row + seed)) - 0.5);
    stone *= 0.80 + 0.35 * fbm3(p * 38.0 + seed);
    float d = box(p - vec2(0.0, h * 0.5), vec2(w, h * 0.5));
    lay(col, mix(stone, hz, haze), d);
    // the walk under the roof, on corbels
    float cr = box(p - vec2(0.0, h - 0.003), vec2(w * 1.18, 0.0065));
    lay(col, mix(stone * (0.72 + 0.4 * step(0.0, p.y - h + 0.003)), hz, haze), cr);
    if (r > 0.0) {
        float t = clamp((p.y - h - 0.003) / r, 0.0, 1.0);
        float rw = w * 1.34 * pow(1.0 - t, 1.22);
        float rd = max(abs(p.x) - rw, h + 0.003 - p.y);
        float rs = clamp(0.40 + 0.55 * p.x / max(rw, 1e-4), 0.0, 1.0);
        vec3 slate = mix(mix(c0.rgb, c1.rgb, 0.75), mix(c2.rgb, c3.rgb, 0.45) * 0.92, rs * rs);
        slate *= 0.82 + 0.26 * smoothstep(0.1, 0.6, fract(p.y / 0.0046)) - 0.10 * hash(vec2(floor(p.x / 0.004), floor(p.y / 0.0046)));
        if (p.y < h + r) lay(col, mix(slate, hz, haze), rd * 0.8);
        // a pennant
        vec2 f = p - vec2(0.0, h + r);
        lay(col, mix(c0.rgb, hz, haze), box(f - vec2(0.0, 0.008), vec2(0.0007, 0.013)));
        float fw = 0.022, fy = 0.0165 + 0.0022 * sin(f.x * 260.0 - T * 3.4 + seed) * f.x / fw;
        if (f.x > 0.0 && f.x < fw) lay(col, mix(mix(vec3(0.62, 0.12, 0.16), vec3(0.95, 0.34, 0.24), f.x / fw), hz, haze), abs(f.y - fy) - 0.0048 * (1.0 - f.x / fw));
    } else {
        // battlements
        float m = step(0.45, fract((p.x + w) / (w * 0.40)));
        if (m > 0.5) lay(col, mix(stone, hz, haze), box(p - vec2(0.0, h + 0.007), vec2(w * 1.18, 0.0045)));
    }
    // arrow slits and windows, some lit
    for (int i = 0; i < 4; i++) {
        float hh = hash(vec2(seed, float(i) + 2.0));
        vec2 v = p - vec2((hh - 0.5) * w * 0.9, h * (0.24 + 0.21 * float(i)));
        if (h * (0.24 + 0.21 * float(i)) > h - 0.016) break;
        float wd = min(box(v, vec2(0.0021, 0.0042)), length(v - vec2(0.0, 0.0042)) - 0.0021);
        float on = step(0.35, hash(vec2(seed + 4.0, float(i))));
        lay(col, mix(mix(c0.rgb * 0.8, vec3(1.0, 0.78, 0.42) * 1.1, on), hz, haze * 0.6), wd);
        col += WARM * on * 0.16 * exp(-max(wd, 0.0) * 150.0) * (1.0 - haze);
    }
}
vec3 sCastle(vec2 q, float T) {
    float hz = -0.10;
    vec2 sp = vec2(0.52, 0.045);
    float d = length(q - sp), y = q.y - hz;
    vec3 col = mix(c3.rgb, c2.rgb, smoothstep(0.0, 0.26, y));
    if (q.y > hz - 0.065) {
    col = mix(col, c1.rgb, smoothstep(0.16, 0.58, y));
    col = min(col + c3.rgb * (0.42 * exp(-d * 5.0) + 0.16 * exp(-d * 1.8)), vec3(1.0, 0.90, 0.78));
    col += starField(q, T) * smoothstep(0.22, 0.5, y) * 0.55;
    // evening clouds, lit from below
    float cn = fbm(vec2(q.x * 1.5 + T * 0.004, q.y * 6.5 + 1.0)), cu = fbm(vec2(q.x * 1.5 + T * 0.004 + 0.05, q.y * 6.5 + 0.72));
    col = mix(col, mix(c1.rgb * 1.1, mix(c2.rgb, c3.rgb, 0.65), clamp(0.5 + (cn - cu) * 3.5, 0.0, 1.0)), smoothstep(0.45, 0.72, cn) * 0.65 * smoothstep(0.02, 0.2, y));
    col = mix(col, vec3(1.15, 1.08, 0.94), smoothstep(0.034, 0.031, d));
    for (int i = 0; i < 2; i++) {
        float z = float(i);
        float h = hz - 0.01 - 0.03 * z + peaks(q.x, 6.0 + z * 5.0, 1.7 + 0.5 * z, 0.20 - 0.05 * z);
        float hd = hz - 0.01 - 0.03 * z + peaks(q.x + 0.010, 6.0 + z * 5.0, 1.7 + 0.5 * z, 0.20 - 0.05 * z);
        vec3 m = mix(mix(c1.rgb, c2.rgb, 0.60 - 0.2 * z), mix(c2.rgb, c3.rgb, 0.6), clamp(0.35 + (h - hd) * 9.0, 0.0, 1.0));
        m = mix(m, mix(c2.rgb, c3.rgb, 0.55), smoothstep(hz + 0.09, hz - 0.02, q.y) * 0.80);
        lay(col, m, q.y - h);
    }
    }
    vec3 cs0 = mix(c1.rgb, c2.rgb, 0.50), cs1 = c1.rgb * 0.62, ch = mix(c2.rgb, c3.rgb, 0.62);
    col = cloudSea(col, q, T, hz, sp, cs0, cs1, ch, c3.rgb, 0, 4, 3.0);
    // the crag
    vec2 c = q - vec2(-0.20, -0.075);
    vec3 haze = mix(c2.rgb, c3.rgb, 0.35);
    if (c.x < 0.42 && c.y < 0.47) {
    float prof = 0.235 + 0.028 * (noise(vec2(c.y * 22.0, 3.0)) - 0.5) + 0.020 * (noise(vec2(c.y * 60.0, 7.0)) - 0.5);
    float crag = max(abs(c.x + 0.01 * sin(c.y * 14.0)) - prof - max(-c.y, 0.0) * 0.32, c.y - 0.004 - 0.014 * noise(vec2(c.x * 26.0, 5.0)));
    float rk = 0.5, rk2 = 0.5;
    if (crag < 0.004) { rk = rockTex(c * vec2(20.0, 13.0)); rk2 = rockTex((c + vec2(0.006, 0.004)) * vec2(20.0, 13.0)); }
    float side = clamp(0.44 + (rk - rk2) * 3.4 + c.x * 1.15, 0.0, 1.0);
    vec3 rock = mix(c1.rgb * 0.45, mix(c2.rgb, c3.rgb, 0.60) * 0.82, side * side) * (0.62 + 0.60 * rk);
    float moss = smoothstep(-0.055, 0.0, c.y + 0.03 * (noise(c * 40.0) - 0.5));
    rock = mix(rock, mix(vec3(0.07, 0.11, 0.09), vec3(0.34, 0.33, 0.16), side), moss * 0.70);
    rock = mix(rock, haze, smoothstep(-0.02, -0.34, c.y) * 0.55);
    // a bridge to the next cliff
    vec2 b = c - vec2(-0.52, -0.020);
    float ax = (fract(b.x / 0.075) - 0.5) * 0.075;
    float br = max(abs(b.x + 0.12) - 0.42, abs(b.y + 0.150) - 0.150);
    br = max(br, -max(box(vec2(ax, b.y + 0.176), vec2(0.028, 0.140)), -1.0));
    br = max(br, -(length(vec2(ax, b.y + 0.036)) - 0.028));
    vec3 bs = mix(c1.rgb * 0.62, mix(c2.rgb, c3.rgb, 0.7) * 0.80, smoothstep(-0.03, 0.03, ax));
    if (br < 0.004) bs *= 0.78 + 0.4 * fbm3(b * 60.0);
    lay(col, mix(bs, haze, 0.20 + smoothstep(-0.02, -0.25, b.y) * 0.6), br);
    lay(col, rock, crag);
    // a waterfall off the edge
    float fx = c.x - 0.165 - 0.010 * sin(c.y * 9.0) + c.y * 0.05;
    if (c.y < 0.0) col = mix(col, mix(vec3(0.9, 0.92, 1.0), c3.rgb, 0.45), smoothstep(0.0085 - c.y * 0.045, 0.0, abs(fx)) * (0.35 + 0.65 * noise(vec2(fx * 420.0, c.y * 22.0 + T * 1.7))) * smoothstep(0.004, -0.01, c.y) * 0.85);
    // towers, back to front
    vec2 g = c - vec2(0.0, -0.006);
    tower(col, g - vec2(-0.070, 0.0), 0.0165, 0.215, 0.085, 1.0, 0.30, haze, T);
    tower(col, g - vec2(0.062, 0.0), 0.0150, 0.235, 0.080, 2.0, 0.28, haze, T);
    tower(col, g - vec2(0.128, 0.0), 0.0150, 0.130, 0.062, 3.0, 0.22, haze, T);
    tower(col, g - vec2(-0.135, 0.0), 0.0160, 0.140, 0.066, 4.0, 0.22, haze, T);
    tower(col, g - vec2(0.004, 0.0), 0.0480, 0.185, 0.105, 5.0, 0.14, haze, T);
    tower(col, g - vec2(0.004, 0.186), 0.0120, 0.100, 0.075, 6.0, 0.14, haze, T);
    tower(col, g - vec2(-0.052, 0.0), 0.0210, 0.150, 0.080, 7.0, 0.08, haze, T);
    tower(col, g - vec2(0.080, 0.0), 0.0230, 0.120, 0.082, 8.0, 0.06, haze, T);
    tower(col, g - vec2(-0.105, 0.0), 0.0280, 0.078, 0.0, 9.0, 0.04, haze, T);
    tower(col, g - vec2(0.140, 0.0), 0.0260, 0.066, 0.0, 10.0, 0.04, haze, T);
    tower(col, g - vec2(0.010, 0.0), 0.1100, 0.050, 0.0, 11.0, 0.02, haze, T);
    tower(col, g - vec2(-0.185, 0.0), 0.0190, 0.094, 0.056, 12.0, 0.0, haze, T);
    tower(col, g - vec2(0.186, 0.0), 0.0180, 0.082, 0.052, 13.0, 0.0, haze, T);
    // the gate
    vec2 gt = g - vec2(0.0, 0.012);
    float gd = min(box(gt, vec2(0.0125, 0.014)), length(gt - vec2(0.0, 0.014)) - 0.0125);
    lay(col, mix(vec3(0.20, 0.10, 0.06), WARM, 0.55 * exp(-gt.y * 60.0 - 0.6)), gd);
    col += WARM * 0.14 * exp(-max(gd, 0.0) * 70.0);
    // trees on the edge
    float tr = spruceRow(c, 0.004, 0.017, 0.040 * smoothstep(0.03, 0.14, abs(c.x)) * step(abs(c.x), 0.225), 8.0);
    lay(col, mix(vec3(0.05, 0.09, 0.08), vec3(0.32, 0.26, 0.14), clamp(c.x * 2.2 + 0.3, 0.0, 1.0)), tr);
    }
    col = cloudSea(col, q, T, hz, sp, cs0, cs1, ch, c3.rgb, 4, 8, 3.0);
    return birds(col, q, T, vec2(-0.55, 0.20), c0.rgb * 1.2);
}

// ---------------------------------------------------------------- 1: whale in the clouds
// p: nose at 0, tail towards +x, length 1; returns d, u, v (-1 belly .. 1 back)
vec3 whaleBody(vec2 p, float T, float s) {
    float u = p.x;
    float bend = 0.060 * sin(u * 2.6 - T * 0.32 + s) * smoothstep(0.15, 1.0, u) + 0.10 * u * u;
    float th = 0.150 * pow(clamp(u, 0.0, 1.0), 0.46) * pow(clamp(1.0 - u, 0.0, 1.0), 1.12) * 1.80 + 0.012 * smoothstep(0.0, 0.25, u);
    float c = bend - 0.030 * smoothstep(0.0, 0.35, u) * (1.0 - u);
    float v = (p.y - c) / max(th, 1e-4);
    float d = abs(p.y - c) - th;
    if (u < 0.10) d = min(max(d, -u), max(d, length(p - vec2(0.10, c)) - 0.112));
    d = max(d, max(-u, u - 1.0));
    return vec3(d, u, v);
}
// the line of the back at u
float whaleTop(float u, float T, float s) {
    float bend = 0.060 * sin(u * 2.6 - T * 0.32 + s) * smoothstep(0.15, 1.0, u) + 0.10 * u * u;
    return bend + 0.150 * pow(u, 0.46) * pow(1.0 - u, 1.12) * 1.80 + 0.012;
}
vec3 whale(vec3 col, vec2 q, vec2 at, float L, float T, float s, vec2 mp, float haze, vec3 hz) {
    vec2 p = rot(q - at, 0.16 + 0.03 * sin(T * 0.16 + s)) / L;
    if (p.x < -0.15 || p.x > 1.25 || abs(p.y) > 0.5) return col;
    float px = AA / L;
    vec3 b = whaleBody(p, T, s);
    float u = clamp(b.y, 0.0, 1.0), v = clamp(b.z, -1.0, 1.0);
    vec3 back = mix(c0.rgb * 1.3, c1.rgb, 0.70), moonc = c3.rgb;
    // flukes, seen from three quarters
    float te = 0.060 * sin(2.6 - T * 0.32 + s) + 0.10;
    float fl = 0.10 * sin(T * 0.32 - 3.2 - s);
    vec2 t = p - vec2(0.985, te);
    float f1 = max(ell(rot(t - vec2(0.070, 0.062 + fl * 0.3), -0.95), vec2(0.105, 0.036)), -ell(rot(t - vec2(0.115, 0.052 + fl * 0.3), -0.95), vec2(0.100, 0.034)));
    float f2 = max(ell(rot(t - vec2(0.072, -0.040 + fl * 0.3), 0.72), vec2(0.100, 0.032)), -ell(rot(t - vec2(0.116, -0.034 + fl * 0.3), 0.72), vec2(0.095, 0.030)));
    float flk = min(smin(f1, tcap(t, vec2(-0.05, -0.004), vec2(0.045, 0.012), 0.013, 0.012), 0.02), f2);
    vec3 fc = back * (0.75 + 0.5 * noise(t * 40.0)) + mix(c2.rgb, moonc, 0.5) * 0.30 * smoothstep(-0.016, 0.0, flk) * smoothstep(-0.02, 0.05, t.y);
    col = mix(col, mix(fc, hz, haze), smoothstep(px, -px, flk));
    // the far fin
    float ff = ell(rot(p - vec2(0.36, -0.145), 0.95 + 0.16 * sin(T * 0.30 + s)), vec2(0.105, 0.021));
    col = mix(col, mix(back * 0.62, hz, haze), smoothstep(px, -px, ff));
    // the body as a round volume
    float nz = sqrt(max(1.0 - v * v, 0.0));
    vec2 md = normalize(mp - q);
    vec3 n = normalize(vec3((0.30 - u) * 0.55, v, nz * 0.85));
    float dif = clamp(dot(n, normalize(vec3(md * 0.9, 0.35))), 0.0, 1.0);
    float jaw = 0.02 - 0.34 * smoothstep(0.0, 0.30, u) + 0.18 * smoothstep(0.35, 0.62, u) - 0.75 * smoothstep(0.55, 0.85, u);
    float belly = smoothstep(jaw + 0.05, jaw - 0.09, v);
    vec3 skin = back * (0.70 + 0.65 * fbm3(vec2(u * 9.0, v * 2.2) + s));
    skin = mix(skin, mix(c2.rgb, moonc, 0.45) * 0.74, belly);
    // throat grooves
    float gr = smoothstep(0.10, 0.45, abs(fract((asin(v) + 0.10 * u) * 9.5) - 0.5));
    skin *= mix(1.0, 0.62 + 0.38 * gr, belly * smoothstep(0.66, 0.42, u));
    vec3 w = skin * (0.38 + 0.95 * dif) + moonc * 0.42 * pow(dif, 3.0) * smoothstep(0.30, 0.95, v);
    // stars live in its back
    vec2 cs = vec2(u * 34.0, v * 6.0), id = floor(cs);
    float h = hash(id + s * 7.0);
    vec2 o = (hash2(id + 3.0) - 0.5) * 0.6, cf = (fract(cs) - 0.5 - o) * vec2(L / 34.0, L * 0.15 / 6.0);
    float st = step(h, 0.34) * (1.0 - belly) * exp(-dot(cf, cf) / (0.0000018 + 0.000004 * hash(id + 9.0)));
    w += vec3(0.72, 0.90, 1.0) * st * (0.45 + 0.45 * sin(T * 0.8 + h * 60.0)) * smoothstep(0.98, 0.7, abs(v));
    // the eye and the mouth line
    vec2 ey = (p - vec2(0.205, whaleBody(vec2(0.205, 0.0), T, s).z * 0.0 - 0.034)) * L;
    w = mix(w, c0.rgb * 0.7, smoothstep(0.0042, 0.0042 - AA * 1.5, length(ey)));
    w += vec3(0.8) * exp(-dot(ey - vec2(-0.0012, 0.0014), ey - vec2(-0.0012, 0.0014)) / 0.0000007);
    w *= 1.0 - 0.45 * smoothstep(0.035, 0.0, abs(v - jaw - 0.02)) * smoothstep(0.26, 0.18, u);
    col = mix(col, mix(w, hz, haze), smoothstep(px, -px, b.x));
    // a small back fin, the near fin
    float df = max(ell(rot(p - vec2(0.665, whaleTop(0.665, T, s) - 0.002), -0.5), vec2(0.040, 0.014)), 0.0) + 0.0;
    col = mix(col, mix(back * 0.80, hz, haze), smoothstep(px, -px, df - 0.0005) * step(b.x, 0.03));
    vec2 np = rot(p - vec2(0.300, -0.115), 1.02 + 0.18 * sin(T * 0.30 + s + 0.5));
    float nf = ell(np + vec2(-0.105, 0.012 * sin(np.x * 20.0)), vec2(0.135, 0.027));
    vec3 nc = mix(back * 1.15, mix(c2.rgb, moonc, 0.5), smoothstep(0.0, 0.022, np.y) * 0.75) * (0.85 + 0.3 * noise(np * 60.0));
    return mix(col, mix(nc, hz, haze), smoothstep(px, -px, nf));
}
vec3 sWhale(vec2 q, float T) {
    float hz = -0.16;
    vec2 mp = vec2(0.47, 0.24);
    float y = q.y - hz;
    vec3 col = mix(mix(c2.rgb, c3.rgb, 0.25), c2.rgb * 0.75, smoothstep(0.0, 0.15, y));
    if (q.y > hz - 0.065) {
    col = mix(col, c1.rgb, smoothstep(0.08, 0.40, y));
    col = mix(col, c0.rgb, smoothstep(0.32, 0.75, y));
    vec2 b = rot(q - vec2(-0.2, 0.25), 0.35);
    col += mix(c2.rgb, vec3(0.65, 0.45, 0.9), 0.4) * 0.30 * gauss(b.y + 0.10 * (fbm3(b * 3.0) - 0.5), 0.12) * fbm(b * 5.0);
    col += starField(q, T) * smoothstep(0.02, 0.25, y);
    col = moonAt(col, q - mp, 0.090, vec3(1.0, 0.95, 0.86));
    float wisp = smoothstep(0.50, 0.78, fbm(vec2(q.x * 1.5 - T * 0.006, q.y * 7.0 + 3.0)));
    col = mix(col, mix(c2.rgb, c3.rgb, 0.35), wisp * 0.35 * smoothstep(0.0, 0.2, y));
    }
    vec3 s0 = mix(c1.rgb, c2.rgb, 0.65), s1 = mix(c0.rgb, c1.rgb, 0.75), h = mix(c2.rgb, c3.rgb, 0.50);
    vec3 gl = vec3(1.0, 0.94, 0.84);
    col = cloudSea(col, q, T, hz, mp, s0, s1, h, gl, 0, 3, 17.0);
    col = whale(col, q, vec2(-0.02 + 0.02 * sin(T * 0.05), 0.075 + 0.010 * sin(T * 0.21)), 0.27, T, 2.4, mp, 0.30, mix(c1.rgb, c2.rgb, 0.7));
    col = cloudSea(col, q, T, hz, mp, s0, s1, h, gl, 3, 5, 17.0);
    col = whale(col, q, vec2(-0.66 + 0.02 * sin(T * 0.04), -0.045 + 0.014 * sin(T * 0.17)), 0.80, T * 0.8, 0.0, mp, 0.05, c1.rgb);
    // spray of light off its back
    for (int i = 0; i < 16; i++) {
        vec2 r = hash2(vec2(float(i), 31.0));
        float t = fract(T * 0.035 + r.x);
        vec2 p = q - vec2(-0.50 + 0.62 * r.y + t * 0.08, 0.02 + 0.10 * r.y * r.x + t * 0.22);
        col += vec3(0.70, 0.88, 1.0) * exp(-dot(p, p) / 0.0000028) * sin(t * 3.14159) * 0.75;
    }
    return cloudSea(col, q, T, hz, mp, s0, s1, h, gl, 5, 8, 17.0);
}

// ---------------------------------------------------------------- 2: fox under the aurora
vec3 auroraAt(vec2 q, float T, vec3 lo, vec3 hi) {
    vec3 col = vec3(0.0);
    for (int i = 0; i < 4; i++) {
        float f = float(i);
        float x = q.x + 0.10 * sin(q.x * 2.3 + T * 0.05 + f * 1.7) + 0.05 * (noise(vec2(q.x * 3.0 + f * 7.0, T * 0.05)) - 0.5);
        float base = 0.02 + 0.075 * f + (0.075 + 0.01 * f) * sin(x * (2.0 + 0.55 * f) + T * 0.045 * (1.0 + 0.2 * f) + f * 2.1) + 0.05 * (noise(vec2(x * 3.6, T * 0.04 + f * 5.0)) - 0.5);
        float h = q.y - base;
        float ray = 0.35 + 0.65 * noise(vec2(x * 46.0 + f * 9.0, T * 0.22)) * (0.5 + noise(vec2(x * 15.0 - T * 0.12, f + 3.0)));
        float pres = smoothstep(0.18, 0.70, noise(vec2(x * 1.5 + T * 0.020 + f * 4.0, f * 3.0 + T * 0.015)));
        float cur = smoothstep(-0.010, 0.016, h) * exp(-max(h, 0.0) * (6.2 + 1.5 * f)) * ray;
        col += (mix(lo, hi, smoothstep(0.02, 0.26, h)) * cur * 0.70 + lo * 0.16 * exp(-h * h * 1900.0) * ray) * pres;
        col += mix(lo, hi, 0.3) * 0.060 * exp(-h * h * 22.0) * pres;
    }
    return col;
}
vec3 snowRange(vec3 col, vec2 q, float base, float seed, float f, float a, vec3 sh, vec3 li, vec3 haze, float lx) {
    if (q.y > base + a * 1.1 + 0.01) return col;
    float h = base + peaks(q.x, seed, f, a), h2 = base + peaks(q.x + 0.010 * lx, seed, f, a);
    if (q.y > h + 0.01) return col;
    float dep = h - q.y;
    float slope = clamp(0.5 + (h - h2) * 30.0, 0.0, 1.0);
    float rk = rockTex(vec2(q.x * 15.0 + dep * 6.0 * (slope - 0.5), q.y * 17.0) + seed);
    float sn = smoothstep(0.34, 0.60, rk + 0.24 - dep * 0.9);
    float fold = clamp(slope + (rk - rockTex(vec2(q.x * 15.0 + 0.12 * lx + dep * 6.0 * (slope - 0.5), q.y * 17.0 + 0.08) + seed)) * 2.6, 0.0, 1.0);
    vec3 m = mix(sh * 0.62, mix(sh, li, fold), sn);
    m = mix(m, haze, smoothstep(0.02, a * 0.95, dep) * 0.85);
    lay(col, m, q.y - h);
    return col;
}
float foxD(vec2 p, float T, float fur) {
    float d = smin(ell(p - vec2(0.05, 0.29), vec2(0.175, 0.29)), ell(p - vec2(-0.045, 0.52), vec2(0.115, 0.20)), 0.10);
    d = smin(d, ell(p - vec2(0.12, 0.155), vec2(0.185, 0.155)), 0.05);
    d = smin(d, tcap(p, vec2(-0.095, 0.44), vec2(-0.125, 0.025), 0.055, 0.032), 0.05);
    d = smin(d, tcap(p, vec2(-0.03, 0.40), vec2(-0.055, 0.025), 0.050, 0.032), 0.04);
    d = smin(d, tcap(p, vec2(-0.13, 0.022), vec2(-0.165, 0.018), 0.022, 0.016), 0.02);
    float hd = smin(ell(p - vec2(-0.085, 0.760), vec2(0.118, 0.105)), tcap(p, vec2(-0.13, 0.765), vec2(-0.300, 0.790), 0.058, 0.016), 0.05);
    float ear = 0.010 * sin(T * 0.7) * step(0.96, sin(T * 0.23));
    hd = smin(hd, tcap(p, vec2(-0.020, 0.82), vec2(0.030 + ear, 0.985), 0.052, 0.003), 0.02);
    hd = smin(hd, tcap(p, vec2(-0.090, 0.83), vec2(-0.078, 1.000), 0.046, 0.003), 0.02);
    return smin(d, hd, 0.07) + fur;
}
float foxTail(vec2 p, float T) {
    float w = 0.018 * sin(T * 0.8);
    float d = tcap(p, vec2(0.20, 0.07), vec2(0.42, 0.075), 0.055, 0.098);
    return smin(d, tcap(p, vec2(0.42, 0.075), vec2(0.66, 0.17 + w), 0.098, 0.010), 0.05);
}
vec3 sFox(vec2 q, float T) {
    vec3 lo = c2.rgb, hi = c3.rgb;
    vec3 col = mix(c1.rgb * 1.15, c0.rgb, smoothstep(-0.12, 0.45, q.y));
    bool low = q.y < -0.262;                                // only the near drifts are down here
    if (!low && q.y > -0.145 + peaks(q.x, 22.0, 1.35, 0.27) - 0.004) { if (q.y > -0.08) col += starField(q, T) * smoothstep(-0.08, 0.15, q.y) * 0.9; col += auroraAt(q, T, lo, hi); }
    vec3 sh = mix(c1.rgb, lo, 0.06), li = mix(vec3(0.66, 0.76, 0.94), lo, 0.20);
    vec3 haze = mix(c1.rgb * 1.2, lo, 0.24);
    if (!low) {
    col = snowRange(col, q, -0.145, 22.0, 1.35, 0.27, sh, li * 0.62, haze, -1.0);
    col = snowRange(col, q, -0.190, 37.0, 2.1, 0.17, sh * 0.85, li * 0.55, haze * 0.92, -1.0);
    }
    for (int i = 0; i < 3; i++) {
        float z = float(i), H = 0.050 + 0.040 * z;
        float g = -0.165 - 0.035 * z + 0.030 * noise(vec2(q.x * 2.3 + z * 4.0, 2.0)) + 0.03 * z * smoothstep(0.1, 0.9, abs(q.x + 0.05));
        float r0 = i == 2 ? 0.30 : -1.0;
        float d = spruceClear(q, g, H * 0.42 + 0.004, H, 51.0 + z, -0.05, r0, r0 + 0.3), up = spruceClear(q + vec2(0.0012, 0.005 + 0.002 * z), g, H * 0.42 + 0.004, H, 51.0 + z, -0.05, r0, r0 + 0.3);
        vec3 tc = mix(sh * 0.62, c0.rgb, 0.25 + 0.25 * z);
        tc = mix(tc, li * 0.62, smoothstep(-0.002, 0.005, up) * 0.60);
        lay(col, mix(tc, haze, 0.40 - 0.18 * z), min(d, q.y - g - H * 0.10 - 0.004 * noise(vec2(q.x * 60.0, z))));
        col = mix(col, haze, 0.35 * exp(-abs(q.y - g) * 45.0) * (1.0 - 0.35 * z));
    }
    // drifts of snow in the light of the sky
    for (int i = 0; i < 3; i++) {
        float z = float(i);
        float g = -0.215 - 0.085 * z + (0.038 + 0.012 * z) * sin(q.x * (2.0 - 0.3 * z) + 1.1 + z * 2.4) + 0.012 * (noise(vec2(q.x * 7.0, z + 30.0)) - 0.5);
        float dep = g - q.y;
        if (dep < -0.01) continue;
        // hidden by the next drift
        float zn = z + 1.0;
        if (i < 2 && q.y < -0.215 - 0.085 * zn + (0.038 + 0.012 * zn) * sin(q.x * (2.0 - 0.3 * zn) + 1.1 + zn * 2.4) - 0.010) continue;
        float tx = fbm(vec2(q.x * 5.0 + dep * 6.0, dep * 30.0 + z * 7.0));
        float rp = fbm3(vec2(q.x * 22.0 + dep * 40.0, dep * 130.0));
        vec3 sn = mix(sh * 1.10, li * 0.92, clamp(0.72 * exp(-dep * 11.0) + 0.55 * (tx - 0.36) + 0.18 * (rp - 0.5), 0.0, 1.0));
        sn += lo * 0.07 * exp(-dep * 9.0) + hi * 0.05 * tx;
        float sp = hash(floor(q / 0.0021));
        sn += step(0.9962, sp) * 0.40 * (0.5 + 0.5 * sin(T * 1.2 + sp * 9000.0));
        lay(col, sn, -dep);
    }
    // the fox, looking up
    float fs = 0.225;
    vec2 at = vec2(0.13, -0.262);
    vec2 p = (q - at) / fs;
    col *= 1.0 - 0.42 * exp(-dot((p - vec2(0.22, -0.02)) * vec2(1.6, 9.0), (p - vec2(0.22, -0.02)) * vec2(1.6, 9.0))) * step(q.y, -0.2);
    if (abs(p.x - 0.15) < 0.75 && p.y > -0.1 && p.y < 1.15) {
        float fur = 0.013 * (noise(vec2(p.x * 60.0 + p.y * 24.0, p.y * 26.0)) - 0.5), px = AA / fs, e = 0.012;
        vec3 amb = vec3(0.46, 0.44, 0.52);
        for (int k = 0; k < 2; k++) {
            bool body = k == 1;
            float d = body ? foxD(p, T, fur) : foxTail(p, T) + fur * 1.6;
            float dx = body ? foxD(p + vec2(e, 0.0), T, fur) : foxTail(p + vec2(e, 0.0), T) + fur * 1.6;
            float dy = body ? foxD(p + vec2(0.0, e), T, fur) : foxTail(p + vec2(0.0, e), T) + fur * 1.6;
            float rnd = clamp(1.0 + d / 0.085, 0.0, 1.0);
            vec3 n = normalize(vec3(vec2(dx - d, dy - d) / e * rnd, 0.35 + 1.0 - rnd));
            vec3 base = mix(vec3(0.42, 0.13, 0.05), vec3(0.86, 0.36, 0.12), 0.35 + 0.65 * noise(p * vec2(26.0, 12.0)));
            if (body) {
                float wh = max(smoothstep(-0.055, -0.115, p.x + 0.35 * (p.y - 0.55)) * step(p.y, 0.70) * smoothstep(0.22, 0.42, p.y), smoothstep(0.762, 0.738, p.y - 0.10 * (p.x + 0.13)) * step(0.62, p.y) * step(p.x, -0.09));
                base = mix(base, vec3(0.88, 0.86, 0.84), wh);
                base = mix(base, vec3(0.07, 0.05, 0.06), max(smoothstep(0.24, 0.12, p.y) * step(p.x, -0.005), smoothstep(0.92, 0.97, p.y)));
            } else base = mix(base, vec3(0.92, 0.92, 0.94), smoothstep(0.47, 0.54, p.x + 0.03 * noise(p * 40.0)));
            float key = clamp(dot(n, normalize(vec3(-0.45, 0.80, 0.35))), 0.0, 1.0);
            vec3 f = base * (amb * 0.80 + mix(li, vec3(1.0, 0.92, 0.84), 0.6) * 1.05 * key);
            f += (lo * 0.75 + 0.18) * pow(1.0 - n.z, 2.2) * clamp(n.y * 0.8 + 0.35, 0.0, 1.0) * 0.75;
            col = mix(col, f, smoothstep(px, -px, d));
        }
        float ey = length((p - vec2(-0.142, 0.785)) * vec2(1.0, 1.5)) - 0.0125, no = length(p - vec2(-0.312, 0.795)) - 0.017;
        col = mix(col, vec3(0.03), smoothstep(px, -px, min(ey, no)));
        col += vec3(0.8, 1.0, 0.9) * exp(-dot(p - vec2(-0.147, 0.790), p - vec2(-0.147, 0.790)) / 0.000022) * 0.8;
    }
    return snowFall(col, q, T * 0.6, li, 0.45);
}

// ---------------------------------------------------------------- 3: mushroom village
void shroom(inout vec3 col, vec2 q, vec2 at, float s, float seed, bool house, vec3 cap, vec3 haze, float hk, float T) {
    vec2 p = (q - at) / s;
    if (abs(p.x) > 0.75 || p.y < -0.1 || p.y > 1.35) return;
    float px = AA / s, lean = (hash(vec2(seed, 1.0)) - 0.5) * 0.10;
    p.x -= lean * p.y;
    // the stem swells at the foot
    float w = house ? 0.205 + 0.060 * pow(1.0 - clamp(p.y / 0.62, 0.0, 1.0), 2.0) + 0.02 * smoothstep(0.45, 0.65, p.y) : 0.060 + 0.030 * pow(1.0 - clamp(p.y / 0.62, 0.0, 1.0), 2.0);
    float st = max(abs(p.x) - w, max(-p.y, p.y - 0.66));
    float sx = p.x / w;
    vec3 sc = mix(vec3(0.24, 0.19, 0.20), vec3(0.86, 0.74, 0.58), clamp(0.40 + 0.42 * sqrt(max(1.0 - sx * sx, 0.0)) - 0.22 * sx, 0.0, 1.0));
    sc *= 0.76 + 0.34 * fbm3(vec2(asin(clamp(sx, -1.0, 1.0)) * 7.0, p.y * 2.6) + seed);
    sc *= 1.0 - 0.55 * smoothstep(0.42, 0.64, p.y);
    col = mix(col, mix(sc * mix(vec3(0.55, 0.62, 0.75), vec3(1.0), 0.5), haze, hk), smoothstep(px, -px, st));
    if (house) {
        vec2 dp = p - vec2(-0.035, 0.115);
        float door = min(box(dp, vec2(0.068, 0.095)), length(dp - vec2(0.0, 0.095)) - 0.068);
        col = mix(col, mix(vec3(0.17, 0.095, 0.055), haze, hk), smoothstep(px, -px, door - 0.017));
        float pl = smoothstep(0.05, 0.16, fract(dp.x * 22.0));
        col = mix(col, mix(vec3(0.44, 0.22, 0.10) * (0.55 + 0.45 * pl), haze, hk), smoothstep(px, -px, door));
        col = mix(col, vec3(1.0, 0.78, 0.38), smoothstep(px, -px, length(dp - vec2(0.0, 0.085)) - 0.026));
        col = mix(col, vec3(1.0, 0.8, 0.4), smoothstep(px, -px, length(dp - vec2(0.044, 0.0)) - 0.009));
        for (int i = 0; i < 2; i++) {
            vec2 wp = p - (i == 0 ? vec2(0.118, 0.33) : vec2(-0.120, 0.40));
            float wd = length(wp) - 0.048;
            col = mix(col, mix(vec3(0.17, 0.095, 0.055), haze, hk), smoothstep(px, -px, wd - 0.014));
            vec3 g = mix(vec3(1.0, 0.62, 0.24), vec3(1.0, 0.88, 0.58), exp(-dot(wp, wp) * 700.0));
            col = mix(col, g, smoothstep(px, -px, max(wd, 0.0055 - min(abs(wp.x), abs(wp.y)))));
            col += WARM * 0.30 * exp(-max(wd, 0.0) * 12.0) * (1.0 - hk);
        }
        // a crooked chimney
        vec2 ch = p - vec2(0.23, 1.02);
        ch.x -= 0.10 * ch.y;
        col = mix(col, mix(vec3(0.26, 0.20, 0.20) * (0.7 + 0.5 * hash(floor(ch * vec2(40.0, 60.0)))), haze, hk), smoothstep(px, -px, box(ch, vec2(0.036, 0.13))));
        vec2 sm = p - vec2(0.245, 1.15);
        if (sm.y > 0.0) col = mix(col, haze * 1.35, 0.42 * gauss(sm.x - 0.05 * sin(sm.y * 14.0 - T * 0.6) - sm.y * 0.3, 0.03 + sm.y * 0.28) * smoothstep(0.20, 0.0, sm.y));
    }
    // the cap: a dome, gills under it
    vec2 c = p - vec2(0.0, 0.60);
    float R = house ? 0.58 : 0.40, Hc = house ? 0.52 : 0.36;
    float gl = ell(c, vec2(R * 0.94, 0.090));
    float ang = c.x / max(0.10, 0.16 + abs(c.y)) * 9.0;
    vec3 gc = mix(vec3(0.24, 0.16, 0.17), vec3(0.88, 0.66, 0.44), 0.32 + 0.32 * smoothstep(0.1, 0.5, abs(fract(ang) - 0.5)));
    gc += WARM * (house ? 0.20 : 0.05) * exp(-abs(c.x) * 5.0);
    if (c.y < 0.02) col = mix(col, mix(gc * 0.80, haze, hk), smoothstep(px, -px, gl));
    float rim = 0.030 * sin(c.x * 9.0 + seed) - 0.035 * (1.0 - pow(abs(c.x) / R, 2.0));
    float dm = max(length(c / vec2(R, Hc)) - 1.0, 0.0);
    float cd = max((length(c / vec2(R, Hc)) - 1.0) * Hc, rim - c.y);
    vec2 u = c / vec2(R, Hc);
    float nz = sqrt(max(1.0 - dot(u, u), 0.0));
    float key = clamp(dot(vec3(u, nz), normalize(vec3(-0.50, 0.75, 0.55))), 0.0, 1.0);
    vec3 cc = cap * (0.28 + 0.95 * key) * (0.84 + 0.32 * fbm3(u * 6.0 + seed));
    // spots on the round surface
    vec2 sv = vec2(atan(u.x, nz + 0.25) * 3.4, asin(clamp(u.y, -1.0, 1.0)) * 3.0) + seed;
    vec2 si = floor(sv), sf = fract(sv) - 0.5 - (hash2(si) - 0.5) * 0.42;
    float sr = 0.15 + 0.17 * hash(si + 4.0), sd = length(sf) - sr;
    float spx = px * 9.0;
    cc = mix(cc, vec3(0.98, 0.92, 0.82) * (0.34 + 0.80 * key), smoothstep(spx, -spx, sd) * step(hash(si + 8.0), 0.78));
    cc += vec3(0.55, 0.85, 0.95) * 0.30 * pow(1.0 - nz, 3.0) * smoothstep(-0.1, 0.8, u.y);
    cc *= 0.62 + 0.38 * smoothstep(rim, rim + 0.09, c.y);
    col = mix(col, mix(cc, haze, hk), smoothstep(px, -px, cd));
}
vec3 sShrooms(vec2 q, float T) {
    vec2 g = (q - vec2(0.02, 0.10)) * vec2(0.80, 1.05);
    float lit = exp(-dot(g, g) * 4.6);
    vec3 col = mix(c0.rgb, c1.rgb, 0.45 + 0.55 * lit) + c2.rgb * lit * 0.62;
    col += c2.rgb * 0.14 * fbm3(q * 3.0 + T * 0.02) * lit;
    // light falling through the crowns
    float ra = atan(q.x - 0.10, 0.80 - q.y);
    col += mix(c2.rgb, vec3(0.8, 1.0, 0.9), 0.4) * 0.24 * smoothstep(0.52, 0.85, noise(vec2(ra * 15.0, T * 0.05))) * smoothstep(-0.35, 0.45, q.y) * lit;
    bool low = q.y < -0.275;                                // moss only
    for (int i = low ? 4 : 0; i < 4; i++) {
        float z = float(i) / 4.0, cell = 0.11 + 0.16 * z;
        float gy = -0.13 - 0.15 * z + 0.03 * noise(vec2(q.x * 3.0, float(i)));
        vec3 tc = mix(mix(c1.rgb, c2.rgb, 0.50 * lit + 0.10), c0.rgb * 0.7, pow(0.12 + 0.88 * z, 0.8));
        float c = floor(q.x / cell), tr = 1.0;
        for (int k = -1; k <= 1; k++) {
            float id = c + float(k);
            vec2 h = hash2(vec2(id, 130.0 + float(i)));
            float cx = (id + 0.5 + (h.y - 0.5) * 0.8) * cell;
            if (h.x < 0.25 || (i > 1 && abs(cx) < 0.42)) continue;
            float yy = q.y - gy, w = (0.008 + 0.040 * z) * (0.75 + 0.5 * h.x);
            w *= 1.0 + 1.2 * exp(-max(yy, 0.0) * 14.0);
            tr = min(tr, abs(q.x - cx - (h.y - 0.5) * 0.12 * yy - 0.006 * sin(yy * 11.0 + h.x * 20.0)) - w * (0.92 + 0.16 * noise(vec2(q.y * 30.0, id))));
        }
        float td = min(tr, q.y - gy - 0.006 * noise(vec2(q.x * 90.0, float(i))));
        if (td < 0.002 || q.y > 0.05) tc *= 0.80 + 0.40 * fbm3(vec2(q.x * 60.0, q.y * 9.0) * (1.2 - 0.6 * z));
        lay(col, tc, td);
        if (q.y > 0.08 - 0.05 * z) {
            vec2 l1 = rot(q, 0.6 + float(i)) * (62.0 - 22.0 * z), l2 = rot(q, 1.9 - float(i)) * (128.0 - 50.0 * z);
            l1 += 1.6 * vec2(noise(l1 * 0.7), noise(l1 * 0.7 + 8.0));
            float lv = fbm3(q * (6.0 - 2.5 * z) + float(i) * 6.0) + 0.26 * (noise(l1) - 0.5) + 0.24 * (noise(l2) - 0.5);
            col = mix(col, tc * 0.9, smoothstep(0.50, 0.56, lv + (q.y - 0.36 + 0.05 * z) * 2.3 + 0.30 * z * smoothstep(0.3, 0.9, abs(q.x))) * 0.95);
        }
        if (abs(q.y - gy - 0.02) < 0.22) col = mix(col, mix(c1.rgb, c2.rgb, 0.85 * lit + 0.1), gauss(q.y - gy - 0.02, 0.09) * 0.45 * (1.0 - z) * (0.4 + 0.6 * fbm3(vec2(q.x * 3.0 - T * 0.014, q.y * 7.0 + float(i)))));
    }
    vec3 red = vec3(0.80, 0.16, 0.12), haze = mix(c1.rgb, c2.rgb, 0.45);
    shroom(col, q, vec2(0.215, -0.175), 0.150, 5.0, true, vec3(0.66, 0.34, 0.60), haze, 0.42, T);
    shroom(col, q, vec2(-0.330, -0.195), 0.185, 3.0, true, vec3(0.84, 0.46, 0.16), haze, 0.28, T);
    // moss: mounds with a warm path
    float gy = -0.215 + 0.030 * sin(q.x * 3.1 + 1.0) + 0.05 * smoothstep(0.35, 0.95, abs(q.x));
    float dep = gy - q.y;
    float tuft = 0.010 * noise(vec2(q.x * 150.0, 2.0)) * noise(vec2(q.x * 40.0, 7.0));
    vec3 ms = mix(vec3(0.05, 0.11, 0.09), vec3(0.20, 0.34, 0.16), fbm(vec2(q.x * 16.0, q.y * 34.0))) * (0.50 + 0.85 * lit);
    ms = mix(ms, c0.rgb * 0.8, smoothstep(0.05, 0.30, dep) * 0.72);
    float pc = 0.045 + 0.13 * sin(dep * 10.0 + 0.4) * smoothstep(0.0, 0.2, dep);
    float pw = 0.014 + dep * 0.17;
    float pm = smoothstep(pw, pw * 0.72, abs(q.x - pc) + 0.012 * noise(q * 60.0)) * step(0.0, dep);
    vec2 cb = vec2((q.x - pc) / (0.10 + dep), 1.0 / (0.07 + dep)) * vec2(3.4, 1.2);
    cb.x += 0.5 * mod(floor(cb.y), 2.0);
    vec2 cf = fract(cb) - 0.5;
    float cob = smoothstep(0.50, 0.30, length(cf * vec2(1.0, 0.95)));
    ms = mix(ms, mix(vec3(0.09, 0.08, 0.10), vec3(0.42, 0.33, 0.27) * (0.7 + 0.5 * hash(floor(cb))), cob) * (0.6 + 0.6 * lit), pm * 0.9);
    ms += WARM * 0.30 * exp(-dot((q - vec2(0.0, -0.265)) * vec2(3.2, 9.0), (q - vec2(0.0, -0.265)) * vec2(3.2, 9.0)));
    lay(col, ms, -dep - tuft);
    shroom(col, q, vec2(0.005, -0.262), 0.330, 1.0, true, red, haze, 0.0, T);
    // ferns close to the eye
    for (int k = -2; k <= 2; k++) {
        float cell = 0.060, id = floor(q.x / cell) + float(k);
        vec2 h = hash2(vec2(id, 177.0));
        float edge = smoothstep(0.45, 0.90, abs((id + 0.5) * cell));
        if (abs((id + 0.5) * cell) < 0.40) continue;
        for (int j = 0; j < 3; j++) {
            float a = (h.x - 0.5) * 1.6 + (float(j) - 1.0) * 0.8, H = (0.03 + 0.05 * h.y) + 0.15 * edge * (0.6 + 0.5 * h.y);
            vec2 p = q - vec2((id + 0.5) * cell, -0.505);
            float v = p.y / H;
            if (v < 0.0 || v > 1.0) continue;
            float cx = a * H * v * v + 0.004 * sin(T * 0.6 + h.x * 9.0) * v;
            float leaf = 0.024 * sin(v * 2.9) * (0.45 + 0.55 * smoothstep(0.0, 0.7, abs(sin(v * 38.0 + abs(p.x - cx) * 130.0))));
            col = mix(col, mix(c0.rgb * 0.5, vec3(0.08, 0.22, 0.17), v), smoothstep(AA, -AA, abs(p.x - cx) - leaf));
        }
    }
    // small ones that glow
    for (int i = 0; i < 11; i++) {
        vec2 h = hash2(vec2(float(i), 210.0));
        float x = (float(i) / 10.0 - 0.5) * ASP * 1.05 + (h.x - 0.5) * 0.05;
        if (abs(x) < 0.19) continue;
        float s = 0.045 + 0.055 * h.y;
        vec2 at = vec2(x, -0.30 - 0.13 * h.x);
        float br = 0.70 + 0.30 * sin(T * 0.5 + h.y * 20.0);
        vec2 gp = q - at - vec2(0.0, s * 0.6);
        col += vec3(0.25, 0.80, 0.85) * 0.22 * br * exp(-dot(gp, gp) / (s * s * 0.9));
        shroom(col, q, at, s, 20.0 + float(i), false, mix(vec3(0.20, 0.75, 0.82), vec3(0.55, 0.45, 0.95), h.x) * (0.8 + 0.5 * br), haze, 0.0, T);
    }
    for (int i = 0; i < 26; i++) {
        float n = float(i);
        vec2 h = hash2(vec2(n, 12.0));
        vec2 p = vec2((h.x - 0.5) * ASP + 0.05 * sin(T * 0.14 + n), -0.34 + 0.62 * h.y + 0.03 * sin(T * 0.19 + n * 1.7));
        float b = pow(0.5 + 0.5 * sin(T * (0.45 + 0.4 * h.x) + n * 2.4), 2.0), r = 0.0010 + 0.0012 * hash(vec2(n, 14.0));
        float d2 = dot(q - p, q - p);
        col += c3.rgb * b * (1.1 * exp(-d2 / (r * r)) + 0.26 * exp(-d2 / (r * r * 40.0)));
    }
    return col;
}

// ---------------------------------------------------------------- 4: balloons over the valley
void balloon(inout vec3 col, vec2 q, vec2 at, float r, float seed, vec2 sp, vec3 haze, float hk, float T) {
    vec2 p = (q - at) / r;
    if (abs(p.x) > 1.15 || p.y > 1.1 || p.y < -2.1) return;
    float px = AA / r;
    float w = p.y > -0.10 ? sqrt(max(1.0 - p.y * p.y * (p.y > 0.0 ? 1.0 : 0.6), 0.0)) : mix(0.20, 0.997, smoothstep(-1.62, -0.02, p.y));
    float d = max(abs(p.x) - w, -1.42 - p.y);
    if (p.y > 0.0) d = length(p) - 1.0;
    float lon = asin(clamp(p.x / max(w, 1e-3), -1.0, 1.0));
    float gore = (lon + 1.5708 + seed) * 3.8197;
    float gi = floor(gore), gf = fract(gore);
    float pal = hash(vec2(seed, 3.0));
    vec3 a = pal < 0.25 ? vec3(0.86, 0.20, 0.16) : pal < 0.5 ? vec3(0.95, 0.62, 0.18) : pal < 0.75 ? vec3(0.16, 0.46, 0.66) : vec3(0.52, 0.24, 0.52);
    vec3 b = pal < 0.5 ? vec3(0.98, 0.90, 0.74) : vec3(0.96, 0.74, 0.40);
    vec3 f = mod(gi, 2.0) < 0.5 ? a : b;
    float band = p.y + 0.12 * abs(gf - 0.5);
    f = mix(f, mix(a * 0.75, b, step(0.5, hash(vec2(seed, 9.0)))), smoothstep(px, -px, abs(band + 0.10) - 0.13));
    f = mix(f, b, smoothstep(px, -px, abs(abs(band + 0.10) - 0.165) - 0.016));
    vec3 n = normalize(vec3(sin(lon), p.y > -0.1 ? p.y : -0.35 + p.y * 0.25, cos(lon)));
    n.x += (gf - 0.5) * 0.30;
    vec2 ld = normalize(sp - at);
    float dif = clamp(dot(normalize(n), normalize(vec3(ld * 1.1, 0.42))), 0.0, 1.0);
    vec3 lit = f * (mix(c1.rgb, c2.rgb, 0.45) * 0.80 + mix(c3.rgb, vec3(1.0), 0.45) * 1.05 * dif);
    lit *= 0.86 + 0.14 * smoothstep(0.0, 0.10, min(gf, 1.0 - gf));
    // the burner lights the skirt now and then
    float bn = smoothstep(0.75, 1.0, sin(T * 0.42 + seed * 5.0));
    lit += vec3(1.0, 0.55, 0.20) * f * bn * exp(-(p.y + 1.42) * 1.9) * 0.9;
    lit += c3.rgb * 0.22 * pow(1.0 - max(cos(lon), 0.0), 3.0) * step(0.0, p.x * ld.x);
    col = mix(col, mix(lit, haze, hk), smoothstep(px, -px, d));
    // ropes, basket, flame
    float ry = clamp((-1.42 - p.y) / 0.30, 0.0, 1.0);
    float rp = abs(abs(p.x) - mix(0.19, 0.125, ry)) - 0.007;
    if (p.y < -1.40 && p.y > -1.74) col = mix(col, mix(c0.rgb, haze, hk), smoothstep(px, -px, rp) * 0.8);
    col += vec3(1.0, 0.72, 0.35) * bn * exp(-dot((p - vec2(0.0, -1.52)) * vec2(16.0, 7.0), (p - vec2(0.0, -1.52)) * vec2(16.0, 7.0)));
    float bk = box(p - vec2(0.0, -1.80), vec2(0.125, 0.085)) - 0.012;
    vec3 wk = mix(vec3(0.24, 0.13, 0.07), vec3(0.72, 0.44, 0.22), clamp(0.5 + p.x * ld.x * 4.0, 0.0, 1.0)) * (0.75 + 0.25 * step(0.5, fract(p.x * 26.0 + 0.5 * step(0.5, fract(p.y * 18.0)))));
    col = mix(col, mix(wk, haze, hk), smoothstep(px, -px, bk));
}
vec3 sBalloons(vec2 q, float T) {
    vec2 sp = vec2(-0.40, 0.055);
    float d = length(q - sp), y = q.y + 0.04;
    // the nearest ridge over this pixel hides the ones behind it
    int st = 0;
    for (int i = 5; i > 0; i--) {
        float z = float(i) / 5.0, base = -0.09 - 0.30 * z * z - 0.05 * z, a = 0.21 - 0.09 * z;
        if (q.y > base + a * 1.2) continue;
        float vly = mix(1.0, 0.40 + 0.75 * smoothstep(0.0, 0.8, abs(q.x - 0.12)), z);
        if (q.y < base + peaks(q.x, 61.0 + float(i) * 3.0, 1.5 + 0.35 * float(i), a) * vly - 0.003) { st = i; break; }
    }
    float g = -0.405 + 0.10 * smoothstep(0.15, 0.95, abs(q.x - 0.10)) + 0.02 * noise(vec2(q.x * 5.0, 3.0));
    if (q.y < g + 0.015 + 0.070 * 0.22 - 0.004) st = 6;
    vec3 col = mix(c3.rgb, c2.rgb, smoothstep(0.0, 0.28, y));
    if (st == 0) {
    col = mix(col, c1.rgb, smoothstep(0.18, 0.62, y));
    col = min(col + c3.rgb * (0.44 * exp(-d * 4.6) + 0.16 * exp(-d * 1.6)), vec3(1.0, 0.90, 0.76));
    float cn = fbm(vec2(q.x * 1.7 - T * 0.004, q.y * 6.0 + 7.0)), cu = fbm(vec2(q.x * 1.7 - T * 0.004 - 0.05, q.y * 6.0 + 6.74));
    col = mix(col, mix(mix(c1.rgb, c2.rgb, 0.7), mix(c3.rgb, vec3(1.0), 0.25), clamp(0.55 + (cn - cu) * 3.5, 0.0, 1.0)), smoothstep(0.46, 0.74, cn) * 0.55 * smoothstep(0.02, 0.2, y));
    col = mix(col, vec3(1.18, 1.10, 0.95), smoothstep(0.036, 0.033, d));
    }
    vec3 haze = mix(c2.rgb, c3.rgb, 0.60);
    balloon(col, q, vec2(0.02 + 0.010 * sin(T * 0.05), 0.120 + 0.008 * sin(T * 0.11)), 0.020, 4.0, sp, haze, 0.55, T);
    balloon(col, q, vec2(0.62, 0.150 + 0.006 * sin(T * 0.10 + 2.0)), 0.017, 7.0, sp, haze, 0.60, T);
    balloon(col, q, vec2(-0.16, 0.205 + 0.006 * sin(T * 0.09 + 1.0)), 0.015, 11.0, sp, haze, 0.60, T);
    for (int i = st; i < 6; i++) {
        float z = float(i) / 5.0;
        float f = 1.5 + 0.35 * float(i), a = 0.21 - 0.09 * z, base = -0.09 - 0.30 * z * z - 0.05 * z;
        float vly = mix(1.0, 0.40 + 0.75 * smoothstep(0.0, 0.8, abs(q.x - 0.12)), z);
        float h = base + peaks(q.x, 61.0 + float(i) * 3.0, f, a) * vly, h2 = base + peaks(q.x - 0.010, 61.0 + float(i) * 3.0, f, a) * vly;
        if (q.y < h + 0.01) {
            float dep = h - q.y;
            float rk = rockTex(vec2(q.x * (17.0 - 5.0 * z), q.y * 17.0) + float(i));
            float rk2 = rockTex(vec2(q.x * (17.0 - 5.0 * z) - 0.12, q.y * 17.0 + 0.08) + float(i));
            float sl = clamp(0.42 + (h - h2) * 24.0 + (rk - rk2) * 2.4 * z, 0.0, 1.0);
            vec3 sh = mix(mix(c1.rgb, c2.rgb, 0.55), mix(c0.rgb, vec3(0.04, 0.12, 0.12), 0.7), z);
            vec3 li = mix(mix(c2.rgb, c3.rgb, 0.50), vec3(0.42, 0.42, 0.22), z * 0.85);
            vec3 m = mix(sh, li, sl * sl * (0.65 + 0.7 * rk));
            m = mix(m, haze, (0.62 - 0.52 * z) * 0.75);
            m = mix(m, mix(haze, c3.rgb, 0.35 * exp(-d * 2.0)), smoothstep(base + 0.055, base - 0.05, q.y) * (0.90 - 0.42 * z));
            lay(col, m, q.y - h);
        }
        // mist lies in the valleys
        if (abs(q.y - base - 0.015) > 0.14) { if (i != 2) continue; }
        else {
        float ms = fbm(vec2(q.x * 2.6 - T * 0.012 * (1.0 + z) + float(i) * 5.0, q.y * 9.0 + float(i) * 2.0));
        col = mix(col, mix(haze, vec3(1.0, 0.92, 0.82), 0.25), smoothstep(0.40, 0.78, ms) * gauss(q.y - base - 0.015, 0.055) * 0.62 * (1.0 - 0.55 * z));
        }
        if (i == 2) {
            balloon(col, q, vec2(0.36 + 0.012 * sin(T * 0.04), 0.075 + 0.010 * sin(T * 0.08 + 1.0)), 0.040, 2.0, sp, haze, 0.32, T);
            balloon(col, q, vec2(-0.62, 0.150 + 0.010 * sin(T * 0.07 + 3.0)), 0.036, 17.0, sp, haze, 0.34, T);
        }
    }
    // spruces on the nearest slope
    vec3 tc = mix(c0.rgb * 0.75, vec3(0.05, 0.08, 0.07), 0.5);
    for (int i = 0; i < 4; i++) {
        float z = float(i) / 3.0, H = 0.070 + 0.045 * z, gg = g + 0.015 - 0.050 * float(i) + 0.012 * noise(vec2(q.x * 6.0, float(i)));
        if (q.y > gg + H * 1.2) continue;
        // the next row stands in front
        if (i < 3 && q.y < gg - 0.050 - 0.012 + (H + 0.015) * 0.22 - 0.004) continue;
        float d1 = spruceRow(q, gg, H * 0.34, H, 71.0 + float(i)), up = spruceRow(q + vec2(0.0016, -0.0022), gg, H * 0.34, H, 71.0 + float(i));
        vec3 t2 = mix(mix(tc * 1.5, haze, 0.30), tc * 0.8, z);
        t2 += vec3(0.50, 0.36, 0.20) * 0.45 * smoothstep(-0.0005, 0.003, up) * (1.0 - 0.45 * z) * exp(-abs(q.x - sp.x) * 0.9);
        t2 = mix(t2, haze, 0.55 * smoothstep(gg + 0.05, gg - 0.02, q.y) * fbm3(vec2(q.x * 4.0 - T * 0.02, q.y * 9.0 + float(i))) * (1.0 - 0.5 * z));
        lay(col, t2, min(d1, q.y - gg - H * 0.22));
    }
    balloon(col, q, vec2(-0.185 + 0.014 * sin(T * 0.035), 0.055 + 0.014 * sin(T * 0.060)), 0.074, 1.0, sp, haze, 0.10, T);
    balloon(col, q, vec2(0.590 + 0.016 * sin(T * 0.030 + 1.0), 0.225 + 0.016 * sin(T * 0.050 + 2.0)), 0.118, 6.0, sp, haze, 0.02, T);
    return birds(col, q, T, vec2(-0.35, 0.28), c1.rgb * 0.8);
}

// ---------------------------------------------------------------- 5: lighthouse
vec3 sLighthouse(vec2 q, float T) {
    float hz = -0.10;
    vec2 L = vec2(-0.300, 0.232), mp = vec2(0.42, 0.27);
    float y = q.y - hz;
    vec3 col = mix(c3.rgb * 0.85, c2.rgb, smoothstep(0.0, 0.13, y));
    col = mix(col, c1.rgb, smoothstep(0.06, 0.36, y));
    col = mix(col, c0.rgb, smoothstep(0.28, 0.72, y));
    col += starField(q, T) * smoothstep(0.10, 0.35, y) * 0.85;
    col = moonAt(col, q - mp, 0.036, vec3(0.94, 0.95, 1.0));
    // heaped clouds, edges lit by the moon
    vec2 u = vec2(q.x * 1.7 + T * 0.006, q.y * 3.6);
    float cn = 0.0, cu = 0.0;
    if (q.y > hz) { cn = fbm(u + 11.0); cu = fbm(u + 11.0 + normalize(mp - q) * 0.10); }
    float cm = smoothstep(0.44, 0.66, cn + 0.10 * gauss(y - 0.16, 0.12) - 0.05);
    vec3 cc = mix(mix(c1.rgb, c0.rgb, 0.25), mix(c2.rgb, vec3(0.86, 0.88, 1.0), 0.30), clamp(0.36 + (cn - cu) * 4.2, 0.0, 1.0));
    col = mix(col, cc, cm * 0.86 * smoothstep(0.0, 0.05, y));
    // the beam turns: wide and pale when it points at us
    float a = T * 0.34, bx = sin(a), fr = cos(a);
    for (int k = 0; k < 2; k++) {
        float s = k == 0 ? 1.0 : -1.0;
        vec2 r = q - L;
        float al = r.x * sign(bx * s) , len = abs(bx) + 0.02;
        float wd = 0.006 + max(al, 0.0) * 0.105 / len;
        float bm = exp(-pow((r.y + al * 0.045) / wd, 2.0)) * smoothstep(0.0, 0.02, al) * exp(-al * 1.35 / len) * len;
        col += vec3(1.0, 0.86, 0.58) * bm * 0.62 * (0.72 + 0.45 * fbm3(vec2(al * 5.0 - T * 0.05, r.y * 14.0)));
    }
    if (q.y < hz && q.x > -0.02) {
        float dep = hz - q.y, per = 1.0 / (0.035 + dep);
        vec2 w = vec2(q.x * (1.6 + per * 0.42), per * 2.7);
        float n = fbm(w + vec2(T * 0.10, T * 0.26)), n2 = fbm(w + vec2(T * 0.10, T * 0.26 + 0.14));
        float slope = (n - n2) * 5.0;
        vec3 sky = mix(mix(c3.rgb * 0.8, c2.rgb, 0.4), c1.rgb, clamp(0.35 + dep * 2.0 - slope * 0.6, 0.0, 1.0));
        vec3 sea = mix(c0.rgb * 1.2, sky, clamp(0.34 + slope * 0.55 + 0.35 * exp(-dep * 14.0), 0.0, 1.0));
        float gl = gauss(q.x - mp.x + (n - 0.5) * 0.25, 0.05 + dep * 0.30);
        sea += vec3(0.86, 0.90, 1.0) * gl * smoothstep(0.02, 0.55, slope) * 0.75;
        sea += WARM * 0.42 * gauss(q.x - L.x - 0.02 + (n - 0.5) * 0.3, 0.035 + dep * 0.12) * smoothstep(-0.1, 0.5, slope) * exp(-dep * 5.0);
        sea = mix(sea, vec3(0.72, 0.80, 0.90), smoothstep(0.60, 0.74, n) * smoothstep(0.35, 0.7, fbm3(w * 5.0)) * 0.42 * smoothstep(0.02, 0.10, dep));
        col = sea;
    }
    // far headland
    float fh = hz + 0.045 * smoothstep(0.30, 0.95, q.x) * (0.6 + 0.8 * noise(vec2(q.x * 9.0, 4.0)));
    if (q.y > hz) lay(col, mix(c1.rgb, c2.rgb, 0.40), q.y - fh);
    // the cliff
    float top = -0.045 - 0.10 * smoothstep(-0.30, 0.10, q.x) * smoothstep(-0.30, 0.10, q.x) + 0.035 * smoothstep(-0.45, -0.95, q.x) + 0.012 * noise(vec2(q.x * 18.0, 2.0));
    float edge = 0.045 + 0.030 * (noise(vec2(q.y * 13.0, 6.0)) - 0.5) + 0.018 * (noise(vec2(q.y * 44.0, 8.0)) - 0.5) - (q.y + 0.10) * 0.42;
    float cl = max(q.y - top, q.x - edge);
    float rk = 0.5, rk2 = 0.5;
    if (cl < 0.006) { rk = rockTex(q * vec2(12.0, 10.0) + 3.0); rk2 = rockTex((q + vec2(0.007, 0.006)) * vec2(12.0, 10.0) + 3.0); }
    float dp = top - q.y;
    float li = clamp(0.32 + (rk - rk2) * 4.2 + 0.5 * exp((q.x - edge) * 22.0), 0.0, 1.0);
    vec3 rc = mix(c0.rgb * 0.75, mix(c1.rgb, c2.rgb, 0.55) * 1.05, li) * (0.45 + 0.95 * rk);
    rc *= 0.80 + 0.34 * smoothstep(0.25, 0.75, noise(vec2(q.x * 3.0, (q.y + 0.10 * q.x) * 46.0 + 4.0 * noise(q * 7.0))));
    rc = mix(rc, rc * vec3(1.18, 1.02, 0.84), 0.6);
    vec3 gr = mix(vec3(0.045, 0.075, 0.075), vec3(0.20, 0.25, 0.17), fbm(vec2(q.x * 42.0, q.y * 85.0)));
    rc = mix(rc, gr, smoothstep(0.045, 0.0, dp + 0.030 * (noise(q * 26.0) - 0.5)));
    rc += WARM * 0.30 * exp(-dot((q - vec2(-0.420, -0.045)) * vec2(6.0, 17.0), (q - vec2(-0.420, -0.045)) * vec2(6.0, 17.0)));
    lay(col, rc, cl - 0.004 * noise(vec2(q.x * 160.0, 1.0)) * step(dp, 0.02));
    // surf at the foot
    float sw = 0.5 + 0.5 * sin(T * 0.55 + q.x * 5.0), sy = -0.235 - 0.10 * smoothstep(0.0, 0.3, q.x - 0.0) ;
    vec2 fp = vec2(q.x - edge, q.y + 0.30);
    float foam = gauss(fp.x - 0.012, 0.028 + 0.020 * sw) * smoothstep(-0.145, -0.24, q.y) * smoothstep(0.32, 0.72, fbm(q * vec2(24.0, 38.0) + vec2(T * 0.22, -T * 0.10)));
    col = mix(col, mix(c2.rgb, vec3(0.92, 0.95, 1.0), 0.65), clamp(foam * 1.15, 0.0, 0.9));
    // the keeper's house
    vec2 h = q - vec2(-0.430, -0.035);
    vec3 ws = vec3(0.60, 0.62, 0.70) * (0.80 + 0.30 * fbm3(h * 90.0));
    lay(col, c0.rgb * 1.6, box(h - vec2(0.030, 0.068), vec2(0.0065, 0.020)));
    lay(col, ws * (0.62 + 0.35 * smoothstep(-0.05, 0.05, h.x)), box(h - vec2(0.0, 0.016), vec2(0.052, 0.026)));
    float rf = max(abs(h.x) * 0.0 + h.y - 0.075, 0.040 - h.y);
    rf = max(rf, abs(h.x) - 0.060 + (h.y - 0.040) * 0.40);
    lay(col, mix(vec3(0.16, 0.08, 0.10), vec3(0.42, 0.19, 0.17), 0.5 + 0.5 * smoothstep(0.1, 0.6, fract(h.y / 0.0060))) * (0.8 + 0.4 * hash(vec2(floor(h.x / 0.005), floor(h.y / 0.0060)))), rf);
    for (int i = 0; i < 3; i++) {
        vec2 w = h - vec2(-0.032 + 0.032 * float(i), i == 1 ? 0.010 : 0.018);
        float wd = box(w, i == 1 ? vec2(0.0065, 0.018) : vec2(0.0072, 0.0078));
        lay(col, i == 1 ? vec3(0.24, 0.12, 0.09) : mix(vec3(1.0, 0.86, 0.52), WARM, smoothstep(0.0, 0.009, length(w))), wd);
        if (i != 1) { lay(col, vec3(0.30, 0.24, 0.22), max(wd, min(abs(w.x), abs(w.y)) - 0.0007)); col += WARM * 0.22 * exp(-max(wd, 0.0) * 70.0); }
    }
    // the tower
    vec2 t = q - vec2(L.x, -0.070);
    float H = 0.262, v = clamp(t.y / H, 0.0, 1.0), tw = mix(0.0365, 0.0215, pow(v, 0.8));
    float sx = clamp(t.x / tw, -1.0, 1.0), rn = sqrt(1.0 - sx * sx);
    float shd = clamp(0.16 + 0.52 * rn + 0.50 * sx, 0.0, 1.0);
    float bnd = smoothstep(-0.006, 0.006, sin(v * 15.7 + 0.3 - 0.10 * rn));
    vec3 pt = mix(vec3(0.62, 0.13, 0.12), vec3(0.88, 0.88, 0.90), bnd);
    pt *= mix(mix(c1.rgb, vec3(0.30), 0.35), vec3(0.98, 0.95, 0.96), shd) * (0.84 + 0.26 * fbm3(vec2(asin(sx) * 9.0, t.y * 70.0))) ;
    pt *= 0.90 + 0.10 * smoothstep(0.0, 0.25, fract(t.y / 0.0072));
    lay(col, pt, max(abs(t.x) - tw, max(-t.y, t.y - H)));
    for (int i = 0; i < 3; i++) {
        vec2 w = t - vec2(0.004 * float(i) - 0.004, 0.050 + 0.075 * float(i));
        lay(col, mix(c0.rgb, WARM, i == 1 ? 0.9 : 0.25), min(box(w, vec2(0.0030, 0.0050)), length(w - vec2(0.0, 0.005)) - 0.0030));
    }
    // gallery, lantern room, dome
    lay(col, vec3(0.13, 0.12, 0.17), box(t - vec2(0.0, H + 0.002), vec2(0.0310, 0.0036)));
    float rail = max(box(t - vec2(0.0, H + 0.013), vec2(0.0300, 0.0085)), min(abs(fract(t.x / 0.0060) - 0.5) * 0.0060 - 0.0006, abs(t.y - H - 0.020) - 0.0008));
    vec2 lm = t - vec2(0.0, H + 0.024);
    float gd = box(lm, vec2(0.0165, 0.0190));
    float flare = pow(max(fr * fr, 0.0), 6.0);
    lay(col, mix(vec3(1.0, 0.80, 0.42), vec3(1.0, 0.97, 0.85), exp(-dot(lm, lm) * 9000.0)) * 1.05, gd);
    lay(col, vec3(0.12, 0.11, 0.16), max(gd, abs(fract(lm.x / 0.0110) - 0.5) * 0.0110 - 0.0008));
    lay(col, vec3(0.16, 0.14, 0.20), rail);
    vec2 dm = t - vec2(0.0, H + 0.043);
    float dome = max(ell(dm, vec2(0.0215, 0.0200)), -dm.y);
    lay(col, mix(vec3(0.24, 0.06, 0.08), vec3(0.72, 0.22, 0.18), clamp(0.5 + dm.x * 26.0, 0.0, 1.0)), min(dome, box(dm - vec2(0.0, 0.026), vec2(0.0008, 0.009))));
    float ld = length(q - L);
    col += vec3(1.0, 0.82, 0.48) * (0.45 * exp(-ld * 26.0) + 0.17 * exp(-ld * 7.0) + flare * 0.35 * exp(-ld * 9.0));
    return col;
}

// ---------------------------------------------------------------- 6: cat over the old town
void houses(inout vec3 col, vec2 q, float base, float cell, float seed, float z, vec3 haze, float hk, vec2 mp, float T) {
    float ci = floor(q.x / cell);
    for (int k = -1; k <= 1; k++) {
        float id = ci + float(k);
        vec2 h = hash2(vec2(id, seed)), h2 = hash2(vec2(id, seed + 5.0));
        float w = cell * (0.50 + 0.10 * h.x), H = cell * (0.95 + 1.00 * h.y);
        vec2 p = q - vec2((id + 0.5 + (h2.x - 0.5) * 0.24) * cell, base);
        float rh = cell * (0.62 + 0.45 * h2.y);
        if (p.y > H + rh * 1.5 || abs(p.x) > w * 1.12 + cell * 0.06) continue;
        bool gable = h2.x > 0.42;
        // the chimney
        vec2 ch = p - vec2(w * (h.x > 0.5 ? 0.52 : -0.52), H + rh * 0.62);
        vec3 brick = mix(c1.rgb * 0.55, vec3(0.34, 0.20, 0.20), 0.55) * (0.75 + 0.4 * hash(floor(ch / cell * vec2(28.0, 40.0))));
        lay(col, mix(brick, haze, hk), box(ch, vec2(cell * 0.055, cell * 0.24)));
        lay(col, mix(brick * 1.3, haze, hk), box(ch - vec2(0.0, cell * 0.24), vec2(cell * 0.075, cell * 0.022)));
        // the wall: old plaster in a few colours
        vec3 pl = h.y < 0.25 ? vec3(0.56, 0.38, 0.30) : h.y < 0.5 ? vec3(0.50, 0.46, 0.40) : h.y < 0.75 ? vec3(0.36, 0.42, 0.50) : vec3(0.52, 0.32, 0.36);
        pl *= mix(c1.rgb * 1.5, vec3(0.75), 0.28) * (0.70 + 0.50 * fbm3(p / cell * 5.0 + id));
        pl *= 0.70 + 0.30 * smoothstep(-w, w, p.x * sign(mp.x - q.x));
        float wall = box(p - vec2(0.0, H * 0.5 - cell), vec2(w, H * 0.5 + cell));
        float t = (p.y - H) / rh;
        float gb = max(abs(p.x) - w * (1.0 - t), H - p.y);
        lay(col, mix(pl, haze, hk), gable ? min(wall, gb * 0.7) : wall);
        // windows with frames, panes and curtains
        float nx = h.x > 0.5 ? 3.0 : 2.0;
        vec2 wc = vec2(2.0 * w / nx, cell * 0.44);
        vec2 wi = floor(vec2(p.x + w, p.y - H + cell * 4.4) / wc), wf = (fract(vec2(p.x + w, p.y - H + cell * 4.4) / wc) - 0.5) * wc;
        float on = step(hash(wi + vec2(id * 7.0, seed)), 0.50) * step(0.06, hash(wi + floor(T / 31.0 + h.x * 5.0) + id));
        vec2 ws = vec2(cell * 0.095, cell * 0.130);
        float wd = box(wf, ws);
        if (p.y < H - cell * 0.06 && abs(p.x) < w) {
            lay(col, mix(pl * 1.35, haze, hk), wd - cell * 0.026);
            vec3 gls = mix(mix(c0.rgb, c1.rgb, 0.8), mix(vec3(1.0, 0.60, 0.24), vec3(1.0, 0.85, 0.52), smoothstep(-ws.y, ws.y, wf.y) * hash(wi + 3.0)), on);
            gls *= 1.0 - 0.35 * on * smoothstep(ws.x * 0.35, ws.x, abs(wf.x));
            lay(col, mix(gls, haze, hk * 0.65), wd);
            lay(col, mix(pl * 1.2, haze, hk), max(wd, min(abs(wf.x), abs(wf.y - ws.y * 0.25)) - cell * 0.010));
            col += WARM * on * 0.17 * exp(-max(wd, 0.0) / cell * 13.0) * (1.0 - hk);
        }
        // the roof: rows of tiles, the moon on its edge
        float rf = gable ? max(abs(abs(p.x) - w * (1.0 - t)) - cell * 0.055, H - cell * 0.09 - p.y) : max(abs(p.x) - w * 1.10 + (p.y - H) * 0.30, max(H - p.y, p.y - H - rh * 0.80));
        if (gable) rf = max(rf * 0.7, p.y - H - rh - cell * 0.06);
        float ty = p.y / (cell * 0.052);
        vec3 tile = mix(vec3(0.24, 0.11, 0.12), vec3(0.50, 0.23, 0.19), hash(vec2(floor(p.x / cell * 22.0 + 0.5 * mod(floor(ty), 2.0)), floor(ty)))) * mix(c1.rgb * 1.6, vec3(0.8), 0.30);
        tile *= 0.60 + 0.45 * smoothstep(0.0, 0.5, fract(ty));
        tile += mix(c2.rgb, vec3(0.9, 0.92, 1.0), 0.4) * 0.15 * smoothstep(0.45, 0.95, gable ? sign(p.x) * sign(mp.x - q.x) : (p.y - H) / rh);
        lay(col, mix(tile, haze, hk), rf);
        // an attic window
        if (gable) {
            vec2 av = p - vec2(0.0, H + rh * 0.30);
            float ad = length(av) - cell * 0.080;
            lay(col, mix(pl * 1.3, haze, hk), ad - cell * 0.022);
            lay(col, mix(mix(c0.rgb, vec3(1.0, 0.74, 0.36), step(0.35, h.x)), haze, hk * 0.65), max(ad, cell * 0.009 - min(abs(av.x), abs(av.y))));
        }
    }
}
vec3 sCat(vec2 q, float T) {
    vec2 mp = vec2(0.250, 0.075);
    vec3 col = mix(mix(c2.rgb, c3.rgb, 0.25), c1.rgb, smoothstep(-0.20, 0.22, q.y));
    col = mix(col, c0.rgb, smoothstep(0.12, 0.55, q.y));
    col += starField(q, T) * smoothstep(-0.05, 0.25, q.y) * 0.8;
    col = moonAt(col, q - mp, 0.185, vec3(1.0, 0.90, 0.72));
    vec2 u = vec2(q.x * 1.6 + T * 0.006, q.y * 6.0 + 2.0);
    float cn = fbm(u), cu = fbm(u + normalize(mp - q + 1e-3) * 0.10);
    col = mix(col, mix(mix(c1.rgb, c2.rgb, 0.4), mix(c2.rgb, c3.rgb, 0.8), clamp(0.42 + (cn - cu) * 4.0, 0.0, 1.0)), smoothstep(0.50, 0.70, cn) * 0.66);
    vec3 haze = mix(c1.rgb, c2.rgb, 0.62);
    // the cathedral behind the roofs
    vec2 k = q - vec2(-0.44, -0.12);
    for (int i = 0; i < 2; i++) {
        vec2 t = k - vec2(i == 0 ? -0.034 : 0.034, 0.0);
        float b = box(t - vec2(0.0, 0.08), vec2(0.0200, 0.115));
        float sp = max(abs(t.x) - 0.0235 * pow(clamp(1.0 - (t.y - 0.195) / 0.150, 0.0, 1.0), 1.15), 0.195 - t.y);
        vec3 st = mix(c1.rgb * 0.80, haze, 0.45) * (0.82 + 0.3 * fbm3(t * 80.0)) * (0.85 + 0.35 * smoothstep(-0.02, 0.02, t.x));
        lay(col, st, b);
        lay(col, st * 0.82, sp);
        lay(col, mix(c0.rgb, WARM, i == 1 ? 0.8 : 0.35), min(box(t - vec2(0.0, 0.140), vec2(0.0042, 0.016)), length(t - vec2(0.0, 0.156)) - 0.0042));
    }
    // everything below the ridge is the near roof
    float rx = q.x - 0.235;
    float ridge = -0.205 - 0.30 * max(rx - 0.42, 0.0) - 0.42 * max(-rx - 0.14, 0.0);
    if (q.y > ridge - 0.014) {
    houses(col, q, -0.215, 0.066, 91.0, 0.0, haze, 0.50, mp, T);
    col = mix(col, haze, 0.35 * smoothstep(-0.04, -0.24, q.y));
    houses(col, q + vec2(0.03, 0.0), -0.345, 0.104, 92.0, 0.5, haze, 0.24, mp, T);
    col = mix(col, haze * 0.8, 0.30 * smoothstep(-0.16, -0.38, q.y));
    houses(col, q + vec2(-0.02, 0.0), -0.545, 0.155, 93.0, 1.0, haze, 0.06, mp, T);
    // smoke from the chimneys
    for (int i = 0; i < 3; i++) {
        vec2 s = q - vec2(i == 0 ? -0.62 : i == 1 ? 0.045 : 0.66, i == 1 ? -0.065 : -0.10);
        if (s.y < 0.0 || s.y > 0.30) continue;
        float w = 0.006 + s.y * 0.11, cx = 0.10 * s.y + 0.012 * sin(s.y * 24.0 - T * 0.5 + float(i));
        col = mix(col, mix(haze, c3.rgb, 0.25), gauss(s.x - cx, w) * (0.2 + 0.9 * fbm3(vec2(s.x * 16.0, s.y * 11.0 - T * 0.20))) * 0.42 * smoothstep(0.30, 0.03, s.y) * smoothstep(0.0, 0.02, s.y));
    }
    }
    // the near roof, tile by tile
    float dep = ridge - q.y;
    if (dep > -0.02) {
        float v = dep * (1.0 + dep * 0.6) / 0.0300;
        float r = floor(v), fx = rx / (0.034 + dep * 0.022) + 0.5 * mod(r, 2.0);
        vec2 c = vec2(fract(fx) - 0.5, fract(v));
        float round_ = c.y - 0.80 + 1.05 * c.x * c.x;
        float cv = sqrt(max(1.0 - 3.6 * c.x * c.x, 0.0));
        float hh = hash(vec2(floor(fx), r));
        vec3 tl = mix(vec3(0.21, 0.09, 0.12), vec3(0.46, 0.20, 0.19), hh) * mix(c1.rgb * 1.5, vec3(0.8), 0.32);
        tl *= (0.42 + 0.62 * cv) * (0.52 + 0.55 * c.y) * (1.0 - 0.55 * smoothstep(-0.04, 0.10, round_));
        tl += mix(c3.rgb, vec3(1.0), 0.3) * 0.15 * smoothstep(0.10, 0.34, c.x) * smoothstep(0.5, 0.36, c.x) * (0.4 + 0.6 * exp(-dep * 5.0)) * (0.7 + 0.6 * hh);
        tl *= 1.0 - 0.45 * smoothstep(0.05, 0.35, dep);
        lay(col, tl, -dep);
        // ridge tiles
        float rr = fract(rx / 0.048) - 0.5;
        float rd = abs(dep - 0.0035) - 0.0088 - 0.0018 * smoothstep(0.30, 0.48, rr);
        lay(col, mix(vec3(0.20, 0.09, 0.12), mix(c3.rgb, vec3(0.6, 0.3, 0.26), 0.55) * 0.74, smoothstep(0.012, -0.006, dep)) * (0.75 + 0.35 * smoothstep(-0.5, 0.45, rr)), rd);
    }
    // the cat, from behind, against the moon
    float cs = 0.235;
    vec2 p = (q - vec2(0.225, -0.198)) / cs;
    float px = AA / cs, br = 1.0 + 0.010 * sin(T * 1.1);
    float fur = 0.007 * (noise(vec2(p.x * 80.0, p.y * 70.0)) - 0.5);
    float cat = smin(ell(p - vec2(0.0, 0.200), vec2(0.215 * br, 0.215)), ell(p - vec2(0.0, 0.420), vec2(0.135 * br, 0.225)), 0.10);
    float hx = 0.012 * sin(T * 0.21);
    vec2 hp = p - vec2(hx, 0.690);
    float hd = ell(hp, vec2(0.130, 0.108));
    float tw = 0.022 * smoothstep(0.985, 1.0, sin(T * 0.9));
    hd = smin(hd, tcap(hp, vec2(-0.078, 0.060), vec2(-0.102 - tw, 0.180), 0.050, 0.004), 0.018);
    hd = smin(hd, tcap(hp, vec2(0.078, 0.060), vec2(0.102, 0.180), 0.050, 0.004), 0.018);
    cat = smin(cat, hd, 0.055) + fur;
    // the tail hangs over the tiles and sways
    float tl = 1.0;
    vec2 pa = vec2(0.150, 0.050);
    for (int i = 1; i <= 7; i++) {
        float t = float(i) / 7.0;
        vec2 pb = vec2(0.150 + 0.30 * t + 0.05 * sin(T * 0.6 + t * 2.0) * t * t, 0.050 - 0.20 * sin(t * 2.5) + 0.13 * t * t * (1.0 + 0.6 * sin(T * 0.6)));
        tl = smin(tl, tcap(p, pa, pb, 0.036 - 0.002 * float(i - 1), 0.036 - 0.002 * float(i)), 0.012);
        pa = pb;
    }
    float all = min(cat, tl + fur);
    vec3 cc = mix(c0.rgb * 0.45, c1.rgb * 0.55, 0.5 * noise(p * vec2(70.0, 24.0)) * smoothstep(0.0, -0.12, all));
    float rim = exp(all * 60.0) * clamp(0.10 + 0.9 * p.y, 0.0, 1.0);
    cc += mix(c3.rgb, vec3(1.0, 0.9, 0.75), 0.4) * rim * 0.62;
    return mix(col, cc, smoothstep(px, -px, all));
}

// ---------------------------------------------------------------- 7: koi pond
float padD(vec2 p, float r, float a) {
    p = rot(p, a);
    float an = atan(p.y, p.x);
    float d = length(p) - r * (1.0 + 0.018 * sin(an * 9.0) + 0.010 * sin(an * 17.0 + 1.0));
    return max(d, -(abs(an) - 0.20) * length(p) * 0.9);
}
void koi(inout vec3 col, vec2 q, float T, float s, float L, vec2 c, vec2 R, float sp) {
    float a = T * sp + s * 2.4;
    vec2 pos = c + vec2(cos(a) * R.x, sin(a * 1.0) * R.y + 0.03 * sin(a * 2.0));
    vec2 vel = normalize(vec2(-sin(a) * R.x, cos(a) * R.y + 0.06 * cos(a * 2.0)) * sign(sp));
    vec2 r = q - pos;
    vec2 p = vec2(-dot(r, vel), dot(r, vec2(-vel.y, vel.x))) / L;
    if (p.x < -0.65 || p.x > 1.05 || abs(p.y) > 0.5) return;
    float px = AA / L;
    float u = p.x + 0.45;                                   // 0 nose .. 1 tail root
    float wave = 0.055 * sin(u * 4.4 - T * 2.1 + s * 5.0) * smoothstep(0.1, 1.0, u) * (0.4 + u);
    float v = p.y - wave;
    float w = 0.118 * pow(clamp(u, 0.0, 1.0), 0.48) * pow(clamp(1.04 - u, 0.0, 1.0), 0.72) * 1.62 + 0.004;
    float d = max(abs(v) - w, max(-u, u - 1.0));
    vec3 wht = vec3(0.98, 0.94, 0.88), red = vec3(0.93, 0.28, 0.08);
    float kind = fract(s * 0.37);
    if (kind > 0.66) { wht = vec3(1.0, 0.70, 0.22); red = vec3(0.96, 0.48, 0.10); }
    // side fins and tail: thin, streaked
    for (int k = 0; k < 2; k++) {
        float sg = k == 0 ? 1.0 : -1.0;
        vec2 f = vec2(u - 0.27, (v * sg) - w * 0.75);
        f = rot(f, -0.70 - 0.14 * sin(T * 1.4 + s + float(k)));
        float fd = max(ell(f - vec2(0.085, 0.0), vec2(0.105, 0.046)), -f.x);
        float st = 0.55 + 0.45 * sin(atan(f.y, f.x + 0.02) * 26.0);
        col = mix(col, mix(wht, red, 0.15) * (0.55 + 0.35 * st), smoothstep(px, -px, fd) * 0.58);
    }
    vec2 t = vec2(u - 0.97, p.y - 0.055 * sin(clamp(u, 0.0, 1.35) * 4.4 - T * 2.1 + s * 5.0) * (0.4 + u));
    float tw = 0.018 + 0.32 * t.x * (1.0 - 0.9 * t.x);
    float td = max(abs(t.y) - tw, max(-t.x, t.x - 0.30 + 0.16 * exp(-t.y * t.y * 260.0)));
    float ts = 0.55 + 0.45 * sin(t.y / max(tw, 0.01) * 15.0);
    col = mix(col, mix(wht, red, 0.25) * (0.50 + 0.40 * ts), smoothstep(px * 1.5, -px * 1.5, td) * (0.78 - 1.3 * max(t.x, 0.0)));
    // the body: round, scaled, patched
    float nv = clamp(v / max(w, 1e-3), -1.0, 1.0), nz = sqrt(1.0 - nv * nv);
    float pt = fbm(vec2(u * 5.0 + s * 9.0, nv * 1.3 + s));
    vec3 b = mix(wht, red, smoothstep(0.47, 0.51, pt));
    if (kind > 0.33 && kind <= 0.66) b = mix(b, vec3(0.05, 0.05, 0.07), smoothstep(0.60, 0.63, fbm(vec2(u * 7.0 + s * 3.0, nv * 1.8 + 7.0))));
    vec2 sc = vec2(u * 46.0, asin(nv) * 5.2);
    sc.x += 0.5 * mod(floor(sc.y), 2.0);
    vec2 sf = fract(sc) - 0.5;
    float scl = smoothstep(0.55, 0.25, length(sf + vec2(0.15, 0.0)));
    b *= mix(1.0, 0.80 + 0.26 * scl, smoothstep(0.20, 0.30, u) * smoothstep(1.0, 0.85, u));
    float key = clamp(dot(normalize(vec3(nv * vec2(-vel.y, vel.x), nz)), normalize(vec3(-0.35, 0.55, 0.75))), 0.0, 1.0);
    b *= 0.30 + 0.80 * key;
    b += vec3(0.9, 1.0, 1.0) * 0.32 * pow(key, 14.0);
    b = mix(b, c1.rgb, 0.12);
    // the fin along the back, eyes
    b = mix(b, mix(wht, red, 0.3) * 0.62, smoothstep(0.012, 0.004, abs(v - 0.01 * sin(u * 9.0 - T))) * smoothstep(0.32, 0.42, u) * smoothstep(0.74, 0.62, u) * 0.75);
    b = mix(b, vec3(0.03), smoothstep(px, -px, length(vec2(u - 0.105, abs(v) - 0.052)) - 0.011));
    col = mix(col, b, smoothstep(px, -px, d));
}
vec3 sKoi(vec2 q, float T) {
    // the bottom: gravel under deep water
    vec2 rq = q + 0.006 * vec2(sin(q.y * 21.0 + T * 0.7), cos(q.x * 19.0 + T * 0.6));
    vec3 col = mix(c0.rgb, c1.rgb, 0.35 + 0.65 * fbm(rq * 2.1 + 3.0));
    vec2 gq = rq * 24.0, gi = floor(gq);
    float m1 = 9.0; vec2 mid = vec2(0.0);
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        vec2 c = gi + vec2(float(x), float(y));
        float d = length(gq - c - 0.5 - (hash2(c) - 0.5) * 0.7) / (0.62 + 0.55 * hash(c + 3.0));
        if (d < m1) { m1 = d; mid = c; }
    }
    float peb = smoothstep(0.95, 0.35, m1);
    col = mix(col * 0.72, mix(col, mix(vec3(0.24, 0.26, 0.24), vec3(0.42, 0.36, 0.28), hash(mid)), 0.32) * (0.75 + 0.5 * peb), 0.75);
    // caustics: two sheets of light
    float ca = 1.0;
    for (int i = 0; i < 2; i++) {
        vec2 u = rot(q, 0.6 + 1.3 * float(i)) * (10.0 + 5.0 * float(i)) + T * vec2(0.10, 0.07) * (float(i) * 2.0 - 1.0);
        u += 0.6 * vec2(noise(u * 0.8 + T * 0.10), noise(u * 0.8 + 7.0 - T * 0.09));
        ca *= pow(1.0 - abs(noise(u) * 2.0 - 1.0), 2.4) + 0.12;
    }
    float beam = exp(-dot(q - vec2(-0.25, 0.22), q - vec2(-0.25, 0.22)) * 1.7);
    col += c2.rgb * min(ca, 0.85) * (0.22 + 0.62 * beam);
    col += c2.rgb * 0.10 * beam;
    // shadows of pads and fish on the bottom, then the fish, lower ones first
    vec2 so = vec2(0.030, -0.040);
    vec2 pc[7] = vec2[7](vec2(0.62, 0.30), vec2(0.44, 0.40), vec2(0.76, 0.08), vec2(-0.70, -0.32), vec2(-0.50, -0.43), vec2(-0.83, -0.10), vec2(0.30, -0.43));
    float pr[7] = float[7](0.150, 0.098, 0.108, 0.158, 0.092, 0.088, 0.074);
    float sh = 0.0;
    for (int i = 0; i < 7; i++) sh = max(sh, smoothstep(0.03, -0.03, length(q - so - pc[i]) - pr[i]));
    col *= 1.0 - 0.52 * sh;
    vec3 deep = mix(c0.rgb, c1.rgb, 0.6);
    for (int k = 0; k < 6; k++) {
        float s = float(k) + 1.0;
        float L = 0.21 + 0.030 * mod(s * 1.7, 3.0);
        vec2 c = vec2(-0.10 + 0.26 * sin(s * 2.1), 0.02 + 0.10 * cos(s * 1.3)), R = vec2(0.40 + 0.08 * sin(s * 3.0), 0.20 + 0.06 * cos(s * 2.0));
        float sp = (mod(s, 2.0) < 0.5 ? -1.0 : 1.0) * (0.060 + 0.012 * mod(s, 3.0));
        // its shadow
        float a = T * sp + s * 2.4;
        vec2 pos = c + vec2(cos(a) * R.x, sin(a) * R.y + 0.03 * sin(a * 2.0));
        vec2 vel = normalize(vec2(-sin(a) * R.x, cos(a) * R.y + 0.06 * cos(a * 2.0)) * sign(sp));
        vec2 r = q - pos - so * 0.8;
        vec2 e = vec2(dot(r, vel) / (L * 0.52), dot(r, vec2(-vel.y, vel.x)) / (L * 0.13));
        col *= 1.0 - 0.45 * exp(-dot(e, e) * 1.6);
        vec3 before = col;
        koi(col, q, T, s, L, c, R, sp);
        if (k < 3) col = mix(before, col, 0.86);
    }
    // the surface: rings, a sheen
    for (int i = 0; i < 4; i++) {
        float per = 7.0 + float(i), n = floor(T / per + float(i) * 0.37), t = fract(T / per + float(i) * 0.37);
        vec2 c = (hash2(vec2(n, float(i) + 40.0)) - 0.5) * vec2(1.4, 0.8);
        float d = length(q - c), w = d - t * 0.24;
        col += vec3(0.75, 0.95, 0.95) * sin(w * 190.0) * exp(-w * w * 2600.0) * (1.0 - t) * 0.17 * smoothstep(0.0, 0.05, t);
    }
    float sheen = fbm(q * vec2(2.4, 4.2) + vec2(T * 0.02, 3.0));
    col = mix(col, mix(c2.rgb, vec3(0.85, 0.95, 1.0), 0.45), smoothstep(0.56, 0.86, sheen) * 0.20);
    // lily pads
    for (int i = 0; i < 7; i++) {
        vec2 p = q - pc[i] - 0.004 * vec2(sin(T * 0.3 + float(i)), cos(T * 0.26 + float(i) * 2.0));
        float r = pr[i], a = hash(vec2(float(i), 3.0)) * TAU, d = padD(p, r, a);
        if (d > 0.02) continue;
        vec2 l = rot(p, a);
        float an = atan(l.y, l.x), rr = length(l) / r;
        float vein = smoothstep(0.10, 0.0, abs(fract(an * 11.0 / TAU + 0.5) - 0.5) * rr * 1.7) * smoothstep(1.0, 0.7, rr);
        vec3 g = mix(vec3(0.05, 0.19, 0.12), vec3(0.24, 0.46, 0.19), clamp(0.42 + 0.9 * (fbm(l * 26.0 + float(i)) - 0.5) + 0.30 * dot(normalize(p + 1e-4), vec2(-0.6, 0.7)) * rr, 0.0, 1.0));
        g = mix(g, vec3(0.42, 0.60, 0.30), vein * 0.50);
        g = mix(g, vec3(0.42, 0.20, 0.15), smoothstep(0.90, 1.0, rr) * 0.60);
        g += vec3(0.70, 0.90, 0.70) * 0.16 * smoothstep(0.55, 0.9, noise(l * 17.0 + 4.0)) * (1.0 - rr);
        lay(col, g, d);
        // a drop of water
        vec2 w = p - r * 0.42 * vec2(cos(a + 2.0), sin(a + 2.0));
        float wr = r * 0.055;
        lay(col, g * 1.45 + 0.10 * smoothstep(-wr, wr, -w.y), length(w) - wr);
        col += exp(-dot(w - wr * vec2(-0.35, 0.40), w - wr * vec2(-0.35, 0.40)) / (wr * wr * 0.05)) * 0.8;
    }
    // lotus: rings of petals, outer first
    for (int f = 0; f < 3; f++) {
        vec2 p = q - (f == 0 ? vec2(0.545, 0.225) : f == 1 ? vec2(-0.610, -0.250) : vec2(0.795, 0.165));
        float S = f == 2 ? 0.042 : 0.070;
        if (length(p) > S * 1.3) continue;
        col *= 1.0 - 0.35 * smoothstep(S * 1.25, S * 0.6, length(p - vec2(0.006, -0.010)));
        for (int k = 0; k < 4; k++) {
            float z = float(k), n = 9.0 - z, R = S * (1.0 - 0.215 * z);
            float a = atan(p.y, p.x) + z * 0.37 + float(f);
            float ca2 = (floor(a / TAU * n) + 0.5) * TAU / n - z * 0.37 - float(f);
            for (int e = -1; e <= 1; e += 2) {
                float ang = ca2 + (float(e) * 0.5 + 0.5) * 0.0 + (e > 0 ? 0.0 : TAU / n * sign(a / TAU * n - floor(a / TAU * n) - 0.5));
                vec2 l = vec2(dot(p, vec2(cos(ang), sin(ang))), dot(p, vec2(-sin(ang), cos(ang))));
                float u = l.x / R;
                float w = R * 0.27 * sin(clamp(u, 0.0, 1.0) * 3.0) * (1.0 - 0.18 * u) + R * 0.02;
                float d = max(abs(l.y) - w, max(-u, u - 1.0) * R);
                vec3 c = mix(vec3(1.0, 0.93, 0.92), vec3(0.93, 0.42, 0.62), pow(clamp(u, 0.0, 1.0), 1.6) * (0.95 - 0.16 * z));
                c *= 0.66 + 0.34 * smoothstep(1.0, 0.0, abs(l.y) / max(w, 1e-4)) + 0.10 * z;
                c *= 0.92 + 0.08 * sin(l.y / R * 90.0);
                c *= 0.84 + 0.20 * dot(vec2(cos(ang), sin(ang)), vec2(-0.6, 0.7));
                lay(col, c, d);
            }
        }
        float cd = length(p) - S * 0.17;
        lay(col, mix(vec3(0.96, 0.66, 0.16), vec3(1.0, 0.88, 0.42), step(0.5, noise(p * 420.0))), cd);
    }
    return col;
}

// ---------------------------------------------------------------- 8: owl and the moon
vec3 sOwl(vec2 q, float T) {
    vec2 mp = vec2(0.17, 0.085);
    vec3 col = mix(mix(c1.rgb, c2.rgb, 0.55), c1.rgb, smoothstep(-0.30, 0.10, q.y));
    col = mix(col, c0.rgb, smoothstep(0.0, 0.75, length(q - mp)));
    col += starField(q, T) * smoothstep(-0.10, 0.2, q.y) * 0.8;
    col = moonAt(col, q - mp, 0.285, mix(c3.rgb, vec3(1.0), 0.35));
    float cn = fbm(vec2(q.x * 1.5 + T * 0.006, q.y * 7.0 + 5.0)), cu = fbm(vec2(q.x * 1.5 + T * 0.006, q.y * 7.0 + 5.3));
    col = mix(col, mix(mix(c1.rgb, c2.rgb, 0.45), mix(c2.rgb, c3.rgb, 0.70), clamp(0.45 + (cn - cu) * 3.0, 0.0, 1.0)), smoothstep(0.50, 0.72, cn) * 0.58);
    // forest below, in mist
    for (int i = q.y < -0.462 ? 3 : 0; i < 4; i++) {
        float z = float(i) / 3.0, H = 0.10 + 0.14 * z;
        float g = -0.22 - 0.25 * z + 0.05 * noise(vec2(q.x * 1.8 + float(i) * 5.0, 2.0)) + 0.05 * z * abs(q.x);
        float d = min(q.y - g - H * 0.20 - 0.02 * noise(vec2(q.x * 14.0, float(i))), min(spruceRow(q, g, H * 0.32, H, 31.0 + float(i)), spruceRow(q + H * 0.14, g - H * 0.06, H * 0.38, H * 0.9, 41.0 + float(i))));
        vec3 hz = mix(c1.rgb, c2.rgb, 0.62);
        vec3 tc = mix(mix(hz, c1.rgb, 0.55), c0.rgb * 0.55, pow(0.15 + 0.85 * z, 0.8));
        tc = mix(tc, hz, smoothstep(g + H * 0.7, g - H * 0.4, q.y) * (0.35 + 0.7 * fbm3(vec2(q.x * 2.5 - T * 0.014, q.y * 7.0 + float(i) * 3.0))) * (1.0 - 0.6 * z));
        lay(col, tc, d);
    }
    // the bough: bark, twigs, leaves
    float bx = q.x + 0.95;
    float cy = -0.155 + 0.035 * sin(bx * 2.6 + 0.4) + 0.010 * sin(bx * 11.0) + 0.05 * smoothstep(0.9, 1.7, bx);
    float bw = 0.030 * pow(clamp(1.0 - bx / 1.72, 0.0, 1.0), 0.75) + 0.0025;
    float bd = max(abs(q.y - cy) - bw * (0.92 + 0.22 * noise(vec2(bx * 32.0, 1.0))), bx - 1.70);
    float leaves = 1.0; vec3 lc = vec3(0.0);
    if (abs(q.y - cy) < 0.24) for (int i = 0; i < 9; i++) {
        float x0 = 0.10 + 0.185 * float(i);
        if (bx < x0 - 0.06 || bx > x0 + 0.24) continue;
        vec2 h = hash2(vec2(float(i), 88.0));
        float y0 = -0.155 + 0.035 * sin(x0 * 2.6 + 0.4) + 0.010 * sin(x0 * 11.0) + 0.05 * smoothstep(0.9, 1.7, x0);
        if (abs(x0 - 1.13) < 0.10) continue;
        float sg = h.x > 0.45 ? 1.0 : -1.0;
        vec2 a = vec2(x0 - 0.95, y0), b = a + vec2(0.10 + 0.07 * h.y, sg * (0.055 + 0.075 * h.y));
        vec2 mpt = mix(a, b, 0.5) + vec2(0.0, sg * -0.012);
        bd = smin(bd, min(tcap(q, a, mpt, 0.0070, 0.0040), tcap(q, mpt, b, 0.0040, 0.0012)), 0.006);
        for (int k = 0; k < 6; k++) {
            vec2 r = hash2(vec2(float(i) * 7.0 + float(k), 99.0));
            vec2 o = mix(a, b, 0.25 + 0.80 * float(k) / 5.0);
            float an = (k % 2 == 0 ? 1.0 : -1.0) * (0.65 + 0.5 * r.x) + sg * 0.5 + 0.06 * sin(T * 0.7 + r.y * 9.0);
            vec2 l = rot(q - o, -an);
            float L = 0.030 + 0.014 * r.y, u = l.x / L;
            float d = max(abs(l.y) - L * 0.26 * sin(clamp(u, 0.0, 1.0) * 3.0) * (1.0 - 0.25 * u), max(-l.x, l.x - L));
            if (d < leaves) { leaves = d; lc = mix(vec3(0.06, 0.10, 0.09), vec3(0.24, 0.27, 0.13), 0.35 + 0.5 * r.x + 0.25 * sign(l.y)) * (1.0 - 0.4 * smoothstep(0.0012, 0.0, abs(l.y))); }
        }
    }
    float bv = (q.y - cy) / max(bw, 0.002);
    vec3 bark = mix(vec3(0.050, 0.038, 0.045), vec3(0.27, 0.19, 0.15), clamp(0.35 + 0.42 * bv, 0.0, 1.0)) * (bd < 0.004 ? 0.50 + 0.95 * fbm(vec2(bx * 14.0, q.y * 130.0)) : 1.0);
    bark += mix(c3.rgb, vec3(1.0), 0.2) * 0.34 * smoothstep(0.45, 1.0, bv) * exp(-abs(q.x - mp.x) * 2.2);
    lay(col, bark, bd);
    lay(col, lc + c3.rgb * 0.12 * exp(min(leaves, 0.0) * 300.0) * exp(-length(q - mp) * 2.0), leaves);
    // the owl
    float os = 0.285;
    vec2 p = (q - vec2(0.180, -0.150)) / os;
    if (abs(p.x) < 0.42 && p.y > -0.35 && p.y < 1.12) {
        float px = AA / os, br = 1.0 + 0.012 * sin(T * 1.0);
        float turn = 0.030 * sin(T * 0.17);
        // tail behind the bough
        float tl = tcap(p, vec2(0.0, 0.10), vec2(0.0, -0.20), 0.095, 0.070);
        vec3 tc = mix(vec3(0.12, 0.08, 0.07), vec3(0.32, 0.22, 0.15), step(0.5, fract(p.y * 13.0))) * (0.75 + 0.25 * step(0.12, fract(p.x * 20.0)));
        if (bd > 0.0) col = mix(col, tc * 0.75, smoothstep(px, -px, tl));
        float fur = 0.010 * (noise(vec2(p.x * 46.0, p.y * 40.0)) - 0.5);
        float body = ell(p - vec2(0.0, 0.385), vec2(0.248 * br, 0.400));
        vec2 hp = p - vec2(turn, 0.755);
        float head = smin(ell(hp, vec2(0.232, 0.185)), min(tcap(hp, vec2(-0.13, 0.10), vec2(-0.205, 0.262), 0.055, 0.004), tcap(hp, vec2(0.13, 0.10), vec2(0.205, 0.262), 0.055, 0.004)), 0.035);
        float d = smin(body, head, 0.06) + fur;
        // breast: rows of feathers with dark shafts
        vec2 f = vec2(p.x * 15.0, p.y * 17.0);
        f.x += 0.5 * mod(floor(f.y), 2.0);
        vec2 ff = fract(f) - 0.5;
        float hh = hash(floor(f));
        float sc = smoothstep(0.52, 0.34, length(ff * vec2(1.0, 0.85) + vec2(0.0, -0.10)));
        vec3 o = mix(vec3(0.26, 0.16, 0.10), vec3(0.74, 0.54, 0.34), sc * (0.72 + 0.28 * hh));
        o = mix(o, vec3(0.15, 0.085, 0.06), smoothstep(0.13, 0.03, abs(ff.x)) * step(ff.y, 0.25) * 0.75);
        // wings folded at the sides
        for (int k = 0; k < 2; k++) {
            float sg = k == 0 ? 1.0 : -1.0;
            vec2 w = vec2(p.x * sg - 0.205, p.y - 0.365);
            float wd = ell(rot(w, 0.13), vec2(0.105, 0.315));
            vec2 g = vec2(w.x * 11.0 + w.y * 2.0, w.y * 14.0);
            g.x += 0.5 * mod(floor(g.y), 2.0);
            vec2 gf = fract(g) - 0.5;
            vec3 wc = mix(vec3(0.10, 0.065, 0.055), vec3(0.42, 0.28, 0.18), smoothstep(0.50, 0.25, length(gf - vec2(0.0, 0.10))) * (0.6 + 0.4 * hash(floor(g))));
            wc = mix(wc, vec3(0.72, 0.58, 0.42), smoothstep(0.10, 0.04, length(gf - vec2(0.05, -0.18))) * 0.65);
            o = mix(o, wc, smoothstep(px * 2.0, -px * 2.0, wd));
            o *= 1.0 - 0.40 * exp(-abs(wd) * 60.0) * step(0.0, wd);
        }
        // head: crown, face discs, brows
        float hk = smoothstep(px * 3.0, -px * 3.0, head + 0.012);
        vec3 crown = mix(vec3(0.16, 0.10, 0.08), vec3(0.48, 0.33, 0.21), noise(vec2(hp.x * 60.0, hp.y * 22.0)));
        o = mix(o, crown, hk);
        for (int k = 0; k < 2; k++) {
            float sg = k == 0 ? 1.0 : -1.0;
            vec2 e = hp - vec2(sg * 0.093, 0.000);
            float r = length(e * vec2(1.0, 0.94));
            float an = atan(e.y, e.x);
            vec3 fc = mix(vec3(0.86, 0.70, 0.48), vec3(0.46, 0.29, 0.18), smoothstep(0.05, 0.115, r)) * (0.80 + 0.22 * sin(an * 34.0 + 3.0 * noise(e * 40.0)));
            o = mix(o, fc, smoothstep(0.122, 0.112, r));
            o = mix(o, vec3(0.09, 0.055, 0.045), smoothstep(0.014, 0.004, abs(r - 0.121)) * 0.85);
        }
        float brow = tcap(vec2(abs(hp.x), hp.y), vec2(0.022, 0.030), vec2(0.185, 0.150), 0.014, 0.020);
        o = mix(o, vec3(0.88, 0.76, 0.58) * (0.75 + 0.3 * noise(hp * 90.0)), smoothstep(0.008, -0.008, brow));
        // shade as a volume: the moon is behind it, the sky in front
        float vol = clamp(-d / 0.17, 0.0, 1.0);
        o *= mix(c2.rgb * 1.15 + 0.10, vec3(0.82, 0.80, 0.86), 0.45) * (0.42 + 0.62 * vol);
        o += mix(c3.rgb, vec3(1.0), 0.35) * exp(d * 46.0) * 0.55;
        // the eyes blink
        float bl = smoothstep(0.985, 0.998, sin(T * 0.55)) ;
        for (int k = 0; k < 2; k++) {
            float sg = k == 0 ? 1.0 : -1.0;
            vec2 e = hp - vec2(sg * 0.093, 0.000);
            float r = length(e);
            vec3 ir = mix(vec3(1.0, 0.72, 0.16), vec3(0.86, 0.36, 0.05), smoothstep(0.018, 0.052, r)) * (0.88 + 0.16 * sin(atan(e.y, e.x) * 22.0));
            ir = mix(ir, vec3(0.02), smoothstep(px, -px, r - 0.027));
            ir = mix(ir, vec3(0.05, 0.03, 0.03), smoothstep(0.046, 0.052, r));
            ir += exp(-dot(e - vec2(0.013, 0.016), e - vec2(0.013, 0.016)) / 0.00006) * 0.95;
            ir = mix(ir, vec3(0.40, 0.26, 0.17), smoothstep(px, -px, 0.055 - 0.110 * bl - e.y) );
            o = mix(o, ir, smoothstep(px, -px, r - 0.053));
        }
        float bk = max(tcap(hp, vec2(0.0, -0.022), vec2(0.0, -0.082), 0.024, 0.004), 0.0 - 1.0);
        o = mix(o, mix(vec3(0.13, 0.10, 0.10), vec3(0.52, 0.45, 0.38), smoothstep(-0.02, 0.012, hp.x)), smoothstep(px, -px, bk));
        col = mix(col, o, smoothstep(px, -px, d));
        // claws over the bough
        for (int k = 0; k < 6; k++) {
            vec2 c = p - vec2((float(k) - 2.5) * 0.040 + (k < 3 ? -0.035 : 0.035), 0.005);
            float cd = tcap(c, vec2(0.0, 0.020), vec2(0.0, -0.040), 0.017, 0.009);
            col = mix(col, mix(vec3(0.20, 0.14, 0.10), vec3(0.62, 0.46, 0.28), clamp(0.6 + c.y * 12.0, 0.0, 1.0)), smoothstep(px, -px, cd));
        }
    }
    return col;
}

// ---------------------------------------------------------------- 9: floating islands
void isle(inout vec3 col, vec2 q, vec2 at, vec2 s, float seed, vec2 sp, vec3 haze, float hk, float T, int kind) {
    at.y += 0.008 * sin(T * 0.12 + seed * 3.0);
    vec2 p = q - at;
    if (abs(p.x) > s.x * 1.25 || p.y > s.x * 1.5 || p.y < -s.y * 3.2) return;
    float x = p.x / s.x;
    float lx = sign(sp.x - at.x);
    // falling water first, behind the rim
    float wx = p.x + s.x * 0.46 * lx - 0.004 * sin(p.y * 30.0);
    if (p.y < 0.0) {
        float fw = s.x * 0.050 * (1.0 - p.y * 2.2), a = smoothstep(fw, fw * 0.2, abs(wx)) * smoothstep(-s.y * 3.0, -s.y * 0.4, p.y);
        col = mix(col, mix(vec3(0.92, 0.96, 1.0), c3.rgb, 0.30), a * (0.30 + 0.70 * noise(vec2(wx / s.x * 90.0, p.y * 24.0 + T * 1.6))) * (0.92 - hk * 0.7));
    }
    // the rock hangs in teeth
    float th = noise(vec2(x * 3.2 + seed, 1.0)) * 0.55 + noise(vec2(x * 8.5 + seed * 2.0, 4.0)) * 0.30 + noise(vec2(x * 21.0 + seed, 6.0)) * 0.15;
    float lower = -s.y * pow(max(1.0 - x * x, 0.0), 0.72) * (0.55 + 0.95 * th);
    float topy = 0.012 * (noise(vec2(x * 4.0 + seed, 9.0)) - 0.5) + s.x * 0.075 * (1.0 - x * x);
    float d = max(max(p.y - topy, lower - p.y), abs(x) * s.x - s.x);
    vec2 rp = p / s.y * vec2(3.6, 2.0) + seed;
    float rk = 0.5, rk2 = 0.5;
    if (d < 0.004) { rk = rockTex(rp); rk2 = rockTex(rp + vec2(0.10 * lx, 0.09)); }
    float dep = clamp((topy - p.y) / s.y, 0.0, 2.0);
    float li = clamp(0.36 + (rk - rk2) * 3.4 + 0.36 * x * lx, 0.0, 1.0);
    vec3 r = mix(mix(c0.rgb, vec3(0.13, 0.09, 0.10), 0.5), mix(vec3(0.62, 0.42, 0.31), c3.rgb, 0.30), li * li) * (0.52 + 0.85 * rk);
    r *= 0.88 + 0.16 * sin(p.y / s.y * 24.0 + 5.0 * noise(vec2(x * 3.0, seed)));
    r = mix(r, haze, 0.35 * smoothstep(0.3, 1.4, dep));
    // turf runs over the rim, roots under it
    float turf = 0.10 + 0.17 * noise(vec2(x * 15.0 + seed, 3.0)) * noise(vec2(x * 5.0, seed));
    vec3 gr = mix(vec3(0.07, 0.15, 0.09), vec3(0.42, 0.50, 0.18), clamp(0.50 + 0.36 * x * lx + 0.8 * (fbm(p / s.x * 15.0 + seed) - 0.5), 0.0, 1.0));
    r = mix(r, gr, smoothstep(turf + 0.03, turf - 0.03, dep));
    lay(col, mix(r, haze, hk), d);
    float gt = p.y - topy - s.x * 0.030 * noise(vec2(x * 60.0, seed)) * noise(vec2(x * 23.0, seed + 2.0));
    if (abs(x) < 0.97) lay(col, mix(gr * 1.10, haze, hk), max(gt, topy - 0.004 - p.y));
    // trees: crowns made of clumps, lit from the sun's side
    int n = kind == 0 ? 7 : 3;
    for (int i = 0; i < n; i++) {
        vec2 h = hash2(vec2(float(i) + seed * 5.0, 61.0));
        float tx = n == 7 ? (i < 4 ? -0.86 + 0.155 * float(i) : 0.42 + 0.17 * float(i - 4)) : -0.45 + 0.42 * float(i) + 0.15 * h.x;
        float S = s.x * (n == 7 ? 0.125 + 0.065 * h.y : 0.26 + 0.12 * h.y);
        vec2 t = p - vec2(tx * s.x, s.x * 0.075 * (1.0 - tx * tx) - 0.003);
        lay(col, mix(vec3(0.17, 0.10, 0.08), haze, hk), abs(t.x - 0.10 * t.y * sin(seed + float(i))) - S * 0.075 + max(-t.y, 0.0) * 9.0 + max(t.y - S * 1.2, 0.0) * 9.0);
        vec2 c = t - vec2(0.0, S * 1.35);
        c.x += 0.02 * S * sin(T * 0.6 + float(i));
        if (dot(c, c) > S * S * 1.8) continue;
        float cl = length(c / vec2(1.0, 0.92)) - S * (0.66 + 0.55 * (billow(c / S * 1.7 + h * 9.0) - 0.45));
        float b1 = billow(c / S * 2.4 + h * 7.0), b2 = billow((c + S * 0.10 * vec2(lx, 1.0)) / S * 2.4 + h * 7.0);
        float k = clamp(0.42 + (b1 - b2) * 1.9 + 0.40 * dot(c / S, vec2(lx * 0.8, 0.6)), 0.0, 1.0);
        bool pink = h.x > 0.72;
        vec3 dk = pink ? vec3(0.34, 0.12, 0.22) : vec3(0.05, 0.13, 0.10), lt = pink ? vec3(1.0, 0.62, 0.66) : vec3(0.52, 0.58, 0.20);
        lay(col, mix(mix(dk, mix(lt, c3.rgb, 0.18), k * k) * (0.82 + 0.35 * noise(c / S * 16.0)), haze, hk), cl);
    }
    if (kind != 0) return;
    // a cottage and a mill
    vec2 h = p - vec2(-0.080 * s.x, s.x * 0.070);
    float U = s.x * 0.13;
    h /= U;
    float px = AA / U;
    float side = clamp(0.5 + 0.5 * h.x * lx, 0.0, 1.0);
    vec3 wl = mix(vec3(0.34, 0.27, 0.30), vec3(0.98, 0.86, 0.68), side);
    col = mix(col, vec3(0.30, 0.18, 0.16), smoothstep(px, -px, box(h - vec2(0.42, 1.35), vec2(0.10, 0.30))));
    col = mix(col, wl, smoothstep(px, -px, box(h - vec2(0.0, 0.42), vec2(0.72, 0.46))));
    float rf = max(max(abs(h.x) - 0.95 + (h.y - 0.80) * 0.62, 0.80 - h.y), h.y - 1.50);
    col = mix(col, mix(vec3(0.32, 0.10, 0.09), vec3(0.88, 0.38, 0.22), side) * (0.72 + 0.35 * smoothstep(0.0, 0.5, fract(h.y * 8.0))), smoothstep(px, -px, rf));
    col = mix(col, vec3(0.30, 0.16, 0.10), smoothstep(px, -px, box(h - vec2(0.05, 0.30), vec2(0.13, 0.32))));
    for (int i = 0; i < 2; i++) {
        vec2 w = h - vec2(i == 0 ? -0.42 : 0.47, 0.46);
        col = mix(col, vec3(1.0, 0.82, 0.46), smoothstep(px, -px, max(box(w, vec2(0.13, 0.15)), 0.022 - min(abs(w.x), abs(w.y)))));
    }
    vec2 m = (p - vec2(0.225 * s.x, s.x * 0.065)) / U;
    float mw = mix(0.50, 0.33, clamp(m.y / 2.0, 0.0, 1.0)), ms = clamp(0.5 + 0.55 * m.x / mw * lx, 0.0, 1.0);
    col = mix(col, mix(vec3(0.33, 0.28, 0.32), vec3(1.0, 0.90, 0.74), ms) * (0.86 + 0.2 * fbm3(m * 5.0)), smoothstep(px, -px, max(abs(m.x) - mw, max(-m.y, m.y - 2.0))));
    float cp = max(ell(m - vec2(0.0, 2.0), vec2(0.42, 0.42)), 2.0 - m.y);
    col = mix(col, mix(vec3(0.30, 0.12, 0.10), vec3(0.80, 0.40, 0.24), ms), smoothstep(px, -px, cp));
    col = mix(col, vec3(0.25, 0.14, 0.10), smoothstep(px, -px, box(m - vec2(0.0, 0.28), vec2(0.12, 0.30))));
    col = mix(col, vec3(1.0, 0.82, 0.46), smoothstep(px, -px, length(m - vec2(0.0, 1.15)) - 0.10));
    vec2 b = rot(m - vec2(0.0, 2.02), T * 0.30);
    for (int i = 0; i < 4; i++) {
        float arm = max(abs(b.y) - 0.022, max(-b.x, b.x - 1.35));
        float sail = box(b - vec2(0.82, 0.13), vec2(0.50, 0.11));
        float grd = min(abs(fract(b.x * 7.0) - 0.5) / 7.0, abs(fract((b.y - 0.02) * 9.0) - 0.5) / 9.0) - 0.012;
        col = mix(col, vec3(0.98, 0.90, 0.76), smoothstep(px, -px, sail) * 0.80);
        col = mix(col, vec3(0.28, 0.17, 0.12), smoothstep(px, -px, min(arm, max(sail, grd))));
        b = vec2(b.y, -b.x);
    }
}
vec3 sIsles(vec2 q, float T) {
    float hz = -0.20;
    vec2 sp = vec2(0.56, 0.02);
    float d = length(q - sp), y = q.y - hz;
    vec3 col = mix(c3.rgb, c2.rgb, smoothstep(0.0, 0.32, y));
    if (q.y > hz - 0.065) {
    col = mix(col, c1.rgb, smoothstep(0.20, 0.72, y));
    col = min(col + c3.rgb * (0.44 * exp(-d * 4.4) + 0.15 * exp(-d * 1.6)), vec3(1.0, 0.91, 0.78));
    col += starField(q, T) * smoothstep(0.45, 0.72, y) * 0.5;
    // towers of cumulus far away
    vec2 u = vec2(q.x * 2.3 + T * 0.004, q.y * 3.0);
    float cn = billow(u + 2.0), cu = billow(u + 2.0 + normalize(sp - q) * 0.13);
    float top = 0.02 + 0.30 * noise(vec2(q.x * 1.7 + T * 0.003, 8.0)) + (cn - 0.62) * 0.26;
    col = mix(col, mix(mix(c1.rgb, c2.rgb, 0.70), mix(c3.rgb, vec3(1.0), 0.25), clamp(0.44 + (cn - cu) * 2.3 + 0.25 * exp((q.y - top) * 16.0), 0.0, 1.0)), smoothstep(0.012, -0.012, q.y - top) * 0.72);
    col = mix(col, vec3(1.18, 1.10, 0.95), smoothstep(0.038, 0.035, d));
    }
    vec3 haze = mix(c2.rgb, c3.rgb, 0.50);
    isle(col, q, vec2(0.250, 0.235), vec2(0.055, 0.060), 3.0, sp, haze, 0.55, T, 1);
    isle(col, q, vec2(-0.705, 0.245), vec2(0.075, 0.080), 5.0, sp, haze, 0.48, T, 1);
    isle(col, q, vec2(0.735, 0.180), vec2(0.070, 0.075), 8.0, sp, haze, 0.45, T, 1);
    vec3 s0 = mix(c1.rgb, c2.rgb, 0.62), s1 = c1.rgb * 0.72, h = mix(c2.rgb, c3.rgb, 0.66);
    col = cloudSea(col, q, T, hz, sp, s0, s1, h, c3.rgb, 0, 4, 29.0);
    isle(col, q, vec2(0.430, -0.020), vec2(0.130, 0.120), 6.0, sp, haze, 0.20, T, 1);
    isle(col, q, vec2(-0.190, 0.010), vec2(0.310, 0.215), 1.0, sp, haze, 0.04, T, 0);
    // a rope bridge between the two
    float a = (q.x - 0.115) / 0.190;
    if (a > 0.0 && a < 1.0) {
        float by = mix(0.010 + 0.008 * sin(T * 0.12 + 3.0), -0.013 + 0.008 * sin(T * 0.12 + 18.0), a) - 0.055 * 4.0 * a * (1.0 - a) * 0.42;
        float pl = max(abs(q.y - by) - 0.0022, 0.0009 - abs(fract(q.x / 0.0065) - 0.5) * 0.0065);
        lay(col, vec3(0.34, 0.20, 0.13), pl);
        lay(col, vec3(0.30, 0.18, 0.12), min(abs(q.y - by - 0.017) - 0.0008, max(abs(q.y - by - 0.009) - 0.009, abs(fract(q.x / 0.019) - 0.5) * 0.019 - 0.0006)));
    }
    col = cloudSea(col, q, T, hz, sp, s0, s1, h, c3.rgb, 5, 8, 29.0);
    return birds(col, q, T, vec2(-0.45, 0.30), c1.rgb * 0.7);
}

void main() {
    vec2 uv = qt_TexCoord0;
    ASP = size.x / max(size.y, 1.0);
    vec2 q = vec2((uv.x - 0.5) * ASP, 0.5 - uv.y);
    AA = 1.0 / max(size.y, 1.0);
    float T = time;
    int m = int(mode + 0.5);
    vec3 col;
    if (m == 0) col = sCastle(q, T);
    else if (m == 1) col = sWhale(q, T);
    else if (m == 2) col = sFox(q, T);
    else if (m == 3) col = sShrooms(q, T);
    else if (m == 4) col = sBalloons(q, T);
    else if (m == 5) col = sLighthouse(q, T);
    else if (m == 6) col = sCat(q, T);
    else if (m == 7) col = sKoi(q, T);
    else if (m == 8) col = sOwl(q, T);
    else col = sIsles(q, T);

    col *= 1.0 + 0.08 * opt.w;
    vec2 p = vec2(q.x / ASP, q.y);
    col *= mix(1.0, 1.0 - 1.2 * dot(p, p), opt.y);
    col *= opt.z;
    // fixed sub-LSB dither: dark gradients don't band
    col += (hash(gl_FragCoord.xy) + hash(gl_FragCoord.xy + 17.3) - 1.0) / 255.0;
    fragColor = vec4(clamp(col, 0.0, 1.0), 1.0) * qt_Opacity;
}
