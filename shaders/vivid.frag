#version 440
// Night scenes with a lot going on (presets with shader: "vivid"). Same uniform block and helpers as scenic.frag.
// Coordinates: q with y UP, height = 1, x = +-aspect / 2; T = seconds (tempo-scaled).
// mode 0 campfire, 1 fireworks over a river, 2 aurora over a mountain lake, 3 sky lanterns, 4 sakura,
// 5 night train, 6 black hole, 7 hyperspace. c0 = shadow, c1..c3 = towards the light.
// opt = stars, vignette, brightness, music energy. Nothing strobes: flashes are soft and local.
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

float rockTex(vec2 p) { return 0.55 * (1.0 - abs(fbm(p * vec2(1.0, 0.45)) * 2.0 - 1.0)) + 0.45 * fbm(p * 2.7 + 5.0); }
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
        col += (mix(lo, hi, smoothstep(0.02, 0.26, h)) * cur * 0.60 + lo * 0.15 * exp(-h * h * 1900.0) * ray) * pres;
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
vec3 cityAbove(vec2 q, float T, float hz, float blurK) {
    float y = q.y - hz;
    vec3 col = mix(mix(c1.rgb, c2.rgb, 0.42), c1.rgb, smoothstep(0.0, 0.26, y));
    col = mix(col, c0.rgb, smoothstep(0.16, 0.62, y));
    col += c2.rgb * 0.24 * exp(-y * 6.0) * (0.55 + 0.75 * gauss(q.x + 0.12, 0.55));
    col += starField(q, T) * smoothstep(0.22, 0.5, y) * 0.6 * blurK;
    vec2 mo = q - vec2(0.50, 0.33);
    float md = length(mo);
    col += c3.rgb * 0.10 * exp(-md * 6.0);
    float cl = smoothstep(0.46, 0.76, fbm(vec2(q.x * 1.3 + T * 0.005, q.y * 5.5)));
    col = mix(col, mix(c1.rgb, c2.rgb, 0.5) * 0.9, cl * 0.40 * smoothstep(0.55, 0.1, y));
    for (int i = 0; i < 4; i++) {
        float z = float(i) / 3.0;
        float cell = 0.040 + 0.022 * z;
        float id = floor((q.x + 0.013 * float(i)) / cell);
        float fx = (fract((q.x + 0.013 * float(i)) / cell) - 0.5) * cell;
        vec2 h = hash2(vec2(id, 60.0 + float(i)));
        float mid = gauss((id + 0.5) * cell + 0.10 - 0.16 * z, 0.52 - 0.12 * z);
        float H = (0.050 + 0.30 * pow(h.x, 3.5) * mid + 0.13 * mid * (0.35 + 0.65 * h.y)) * (1.12 - 0.42 * z);
        float w = cell * (0.38 + 0.12 * fract(h.y * 7.0));
        float kind = fract(h.x * 31.7);
        float d = box(vec2(fx, y - H * 0.5), vec2(w, H * 0.5));
        // set-backs and spires on the tall ones
        if (H > 0.13) {
            if (kind < 0.30) d = min(d, box(vec2(fx, y - H - 0.010), vec2(w * 0.60, 0.012)));
            else if (kind < 0.55) d = max(d, (y - H + 0.030) + (fx / w) * 0.028);
            else if (kind < 0.70) d = max(d, length(vec2(fx / w * 0.020, max(y - H + 0.020, 0.0))) - 0.020);
            if (H > 0.24) d = min(d, box(vec2(fx, y - H - 0.022), vec2(0.0009, 0.034)));
        }
        vec3 bc = mix(mix(c1.rgb, c2.rgb, 0.38), c0.rgb * 0.95, 0.30 + 0.62 * z);
        bc = mix(bc, mix(c1.rgb, c2.rgb, 0.62), 0.55 * exp(-y * 13.0) * (1.0 - 0.6 * z));
        bc *= 1.0 + 0.30 * smoothstep(w, -w, fx) * (1.0 - z * 0.5);
        // windows: lit by floors, a few change over time
        vec2 ws = vec2(0.0042 + 0.0012 * z, 0.0066 + 0.0016 * z);
        vec2 wp = vec2(fx + 0.5, y) / ws, wi = floor(wp), wf = fract(wp) - 0.5;
        float hh = hash(wi + vec2(id * 13.0, float(i) * 71.0));
        float busy = 0.20 + 0.38 * hash(vec2(id, 5.0 + float(i))) + 0.22 * step(0.80, hash(vec2(wi.y, id)));
        float sw = hash(wi + floor(T / 23.0 + hh * 9.0));
        float on = step(hh, busy) * step(0.10, sw);
        float win = smoothstep(0.42, 0.30, abs(wf.x)) * smoothstep(0.38, 0.26, abs(wf.y)) * step(abs(fx), w - ws.x * 0.6) * step(y, H - 0.006) * step(d, -0.003);
        float hue = hash(vec2(id, wi.y * 0.25) + hh);
        vec3 wc = hue < 0.66 ? vec3(1.0, 0.76, 0.44) : hue < 0.90 ? vec3(0.72, 0.88, 1.0) : c3.rgb;
        bc += wc * win * on * (0.36 + 0.50 * hash(wi + 3.0)) * (0.55 + 0.35 * z);
        // a lit edge or sign on some
        float ns = hash(vec2(id, 90.0 + float(i)));
        if (ns > 0.80 && H > 0.09) {
            vec3 nc = ns > 0.90 ? c3.rgb : c2.rgb * 1.3;
            bc += nc * exp(-abs(abs(fx) - w + 0.0012) * 900.0) * 0.75 * smoothstep(0.0, H, y);
        }
        col = mix(col, bc, fill(d));
        if (H > 0.24) {
            vec2 b = vec2(fx, y - H - 0.056);
            col += vec3(1.0, 0.18, 0.14) * exp(-dot(b, b) * 90000.0) * (0.25 + 0.75 * pow(0.5 + 0.5 * sin(T * 1.6 + h.x * 20.0), 3.0));
        }
        // haze between the rows
        col = mix(col, mix(c1.rgb, c2.rgb, 0.55), 0.30 * exp(-y * 9.0) * (1.0 - z));
    }
    return col;
}

// ---------------------------------------------------------------- 0: campfire
vec3 heat(float t) {
    t = clamp(t, 0.0, 1.0);
    return mix(vec3(0.0), c2.rgb * 0.62, smoothstep(0.0, 0.32, t)) + (c3.rgb - c2.rgb * 0.45) * smoothstep(0.24, 0.62, t) + vec3(0.30, 0.42, 0.50) * smoothstep(0.62, 1.0, t);
}
// one body of flame: p from its foot, h height, w half width; 0..1 temperature
float flameT(vec2 p, float h, float w, float T, float s) {
    float y = p.y / h;
    if (y < -0.12 || y > 1.5 || abs(p.x) > w * 2.6) return 0.0;
    float yy = max(y, 0.0);
    float wob = (noise(vec2(p.y * 9.0 - T * 1.9, s)) - 0.5) * 0.10 * yy + (noise(vec2(p.y * 24.0 - T * 3.4, s + 4.0)) - 0.5) * 0.045 * yy;
    vec2 u = vec2((p.x + wob) / w, yy);
    float n = fbm(vec2(u.x * 1.5 + s, y * 2.0 - T * 1.35));
    float n2 = noise(vec2(u.x * 4.5 + s * 2.0, y * 5.0 - T * 2.6));
    float prof = pow(yy + 0.05, 0.28) * pow(max(1.12 - yy - (n - 0.5) * 1.25, 0.0), 0.95) * 1.20;
    float d = prof - abs(u.x) - (n2 - 0.5) * 0.45 * yy;
    float t = smoothstep(0.0, 0.75, d) * (1.05 - 0.42 * yy);
    t *= 0.62 + 0.62 * smoothstep(0.30, 0.66, n + 0.25 * (n2 - 0.5));
    return t * smoothstep(-0.12, 0.05, y);
}
vec3 logAt(vec2 p, vec2 a, vec2 b, float r, vec3 col, float glow, float s) {
    vec2 ba = b - a, pa = p - a;
    float L = length(ba);
    vec2 u = ba / L;
    float x = dot(pa, u), y = dot(pa, vec2(-u.y, u.x));
    float d = max(abs(y) - r * (0.94 + 0.12 * noise(vec2(x * 90.0, s))), abs(x - L * 0.5) - L * 0.5);
    if (d > AA) return col;
    float v = y / r, nz = sqrt(max(1.0 - v * v, 0.0));
    float bk = fbm(vec2(x * 22.0 + s, asin(clamp(v, -1.0, 1.0)) * 5.0));
    float crack = smoothstep(0.10, 0.0, abs(noise(vec2(x * 48.0 + s * 3.0, v * 2.4)) - 0.5));
    vec3 c = mix(vec3(0.045, 0.028, 0.024), vec3(0.24, 0.135, 0.080), bk * nz);
    c += c2.rgb * 0.50 * glow * (0.35 + 0.65 * nz) * bk;
    c = mix(c, heat(0.50 + 0.25 * bk) * glow + c * (1.0 - glow), crack * 0.75);
    return mix(col, c, fill(d));
}
vec3 sFire(vec2 q, float T) {
    vec2 F = vec2(0.10, -0.300);
    float fl = 0.90 + 0.10 * noise(vec2(T * 2.1, 1.0)) + 0.08 * (noise(vec2(T * 5.0, 2.0)) - 0.5);
    vec3 col = mix(mix(c1.rgb, vec3(0.16, 0.22, 0.34), 0.45), c0.rgb, smoothstep(-0.15, 0.50, q.y));
    vec2 b = rot(q - vec2(0.15, 0.25), 0.7);
    col += vec3(0.16, 0.18, 0.30) * gauss(b.y + 0.08 * (fbm3(b * 4.0) - 0.5), 0.16) * fbm(b * 5.0);
    col += starField(q, T) * smoothstep(-0.08, 0.15, q.y);
    lay(col, mix(c1.rgb, vec3(0.12, 0.17, 0.28), 0.5), q.y + 0.14 - peaks(q.x, 14.0, 1.5, 0.20));
    // the wood around the clearing, lit from the fire
    vec2 df = q - F;
    for (int i = q.y < -0.246 ? 4 : 0; i < 4; i++) {
        float z = float(i) / 3.0, H = 0.15 + 0.40 * z;
        float g = -0.170 - 0.065 * z + 0.015 * noise(vec2(q.x * 4.0, float(i)));
        float r0 = i == 0 ? -1.0 : 0.08 + 0.38 * z;
        float tr = spruceClear(q, g, H * 0.31, H, 61.0 + float(i), 0.04, r0, r0 + 0.3), d = min(q.y - g - H * 0.08, tr);
        vec2 to = normalize(F + vec2(0.0, 0.10) - q);
        float up = spruceClear(q + to * (0.003 + 0.005 * z), g, H * 0.31, H, 61.0 + float(i), 0.04, r0, r0 + 0.3);
        vec3 tc = mix(mix(c1.rgb, c0.rgb, 0.4), c0.rgb * 0.75, z);
        float near = exp(-length(df - vec2(0.0, 0.06)) * 3.0);
        tc += c2.rgb * near * fl * (0.10 + 0.60 * smoothstep(-0.001, 0.005, up) * step(tr, 0.0) + 0.20 * noise(q * 130.0)) * (0.35 + 0.65 * z);
        lay(col, tc, d);
        col = mix(col, mix(c1.rgb, vec3(0.20, 0.22, 0.30), 0.4), 0.22 * exp(-abs(q.y - g) * 22.0) * (1.0 - z));
    }
    // the ground: grass and needles
    float gy = -0.225 + 0.012 * sin(q.x * 4.0 + 1.0) + 0.006 * noise(vec2(q.x * 110.0, 2.0)) * noise(vec2(q.x * 37.0, 3.0));
    vec2 e = df * vec2(1.0, 2.6);
    float lit = exp(-length(e) * 3.2) * fl;
    if (q.y < gy + 0.002) {
        float dep = gy - q.y;
        vec2 gp = vec2(q.x / (0.35 + dep * 1.6), log(0.05 + dep) * 3.0);
        float tx = fbm(gp * vec2(14.0, 7.0)), bl = noise(vec2(gp.x * 95.0, gp.y * 9.0));
        vec3 g = mix(vec3(0.020, 0.028, 0.030), vec3(0.055, 0.075, 0.055), tx) + (c2.rgb * 0.75 + c3.rgb * 0.35) * lit * (0.25 + 0.95 * tx * (0.6 + 0.8 * bl));
        lay(col, g, -dep);
    }
    // a tent with a lamp in it
    vec2 t = q - vec2(-0.470, -0.262);
    float tw = 0.155 - t.y * 0.86;
    float td = max(abs(t.x + 0.012 * sin(t.y * 20.0) * step(t.x, 0.0)) - tw - 0.012 * pow(clamp(1.0 - t.y / 0.17, 0.0, 1.0), 3.0), max(-t.y, t.y - 0.172));
    float fold = 0.5 + 0.5 * sin(t.x * 46.0 / (0.3 + tw * 5.0) + 1.0);
    vec3 tc = mix(vec3(0.42, 0.17, 0.07), vec3(1.0, 0.62, 0.26), exp(-length((t - vec2(-0.01, 0.045)) * vec2(1.0, 0.9)) * 11.0)) * (0.62 + 0.10 * fold);
    tc += c2.rgb * 0.18 * smoothstep(-0.05, 0.12, t.x) * fl;
    lay(col, tc, td);
    float fp = max(abs(t.x - 0.02) - (0.052 - t.y * 0.42), max(-t.y, t.y - 0.118));
    lay(col, mix(vec3(0.20, 0.08, 0.05), vec3(1.0, 0.76, 0.42), exp(-length(t - vec2(0.02, 0.035)) * 16.0)), fp);
    lay(col, vec3(0.16, 0.07, 0.04), abs(abs(t.x - 0.02) - (0.052 - t.y * 0.42)) - 0.0012 + step(0.118, t.y) + step(t.y, 0.0));
    col += vec3(1.0, 0.55, 0.22) * 0.10 * exp(-max(td, 0.0) * 18.0) * step(0.0, td);
    // smoke
    if (df.y > 0.10) {
        float sy = df.y - 0.10, cx = 0.06 * sin(df.y * 5.0 - T * 0.35) + df.y * 0.10;
        float sm = gauss(df.x - cx, 0.03 + sy * 0.20) * fbm(vec2(df.x * 9.0 - T * 0.05, df.y * 6.0 - T * 0.45));
        col += mix(c2.rgb * 0.45, vec3(0.20, 0.22, 0.28), smoothstep(0.0, 0.3, sy)) * sm * 0.42 * smoothstep(0.0, 0.08, sy) * exp(-sy * 1.8);
    }
    col += (c2.rgb * 0.30 * exp(-length(df - vec2(0.0, 0.09)) * 4.2) + c3.rgb * 0.20 * exp(-length(df - vec2(0.0, 0.07)) * 10.0)) * fl;
    // flames behind the logs, stones, logs, flames in front
    float t1 = max(flameT(df - vec2(0.0, 0.012), 0.255, 0.078, T, 1.0), max(flameT(df - vec2(-0.042, 0.008), 0.165, 0.044, T * 1.1, 7.0), flameT(df - vec2(0.045, 0.010), 0.185, 0.046, T * 1.05, 13.0)));
    col = mix(col, heat(t1), smoothstep(0.02, 0.45, t1)) + heat(t1) * 0.25;
    if (abs(df.x) < 0.21 && abs(df.y + 0.02) < 0.08) for (int i = 0; i < 9; i++) {
        float a = (float(i) + 0.5) / 9.0 * 3.14159;
        vec2 h = hash2(vec2(float(i), 71.0));
        vec2 c = vec2(-cos(a) * 0.150, -sin(a) * 0.040 - 0.004), sp = df - c;
        vec2 r = vec2(0.024 + 0.007 * h.x, 0.016 + 0.006 * h.y);
        float sd = ell(sp, r) + 0.004 * (noise(sp * 90.0 + h * 9.0) - 0.5);
        vec2 toF = normalize(-c + vec2(0.0, 0.05) );
        float l = clamp(0.30 + 0.85 * dot(sp / r, toF), 0.0, 1.0);
        vec3 st = mix(vec3(0.030, 0.032, 0.040), vec3(0.15, 0.13, 0.13), noise(sp * 160.0 + h * 5.0)) + (c2.rgb * 0.62 + c3.rgb * 0.22) * l * l * fl * (0.55 + 0.6 * noise(sp * 120.0));
        col *= 1.0 - 0.5 * smoothstep(0.010, -0.004, ell(sp + vec2(0.0, 0.010), r));
        lay(col, st, sd);
    }
    col = logAt(df, vec2(-0.118, -0.006), vec2(0.070, 0.056), 0.0145, col, 0.55, 2.0);
    col = logAt(df, vec2(0.122, -0.008), vec2(-0.064, 0.060), 0.0150, col, 0.60, 5.0);
    col = logAt(df, vec2(-0.090, -0.018), vec2(0.098, -0.012), 0.0165, col, 0.75, 9.0);
    float t2 = max(flameT(df - vec2(-0.012, -0.004), 0.120, 0.040, T * 1.15, 21.0), flameT(df - vec2(0.036, -0.004), 0.085, 0.026, T * 1.2, 27.0)) * 0.92;
    col = mix(col, heat(t2), smoothstep(0.06, 0.55, t2) * 0.9);
    // sparks
    if (abs(df.x - 0.06) < 0.30 && df.y > 0.03) for (int i = 0; i < 30; i++) {
        vec2 h = hash2(vec2(float(i), 5.0));
        float lf = fract(T * (0.10 + 0.10 * h.x) + h.y), s = float(i);
        vec2 p = df - vec2((h.x - 0.5) * 0.08 + lf * (0.10 + 0.14 * (h.y - 0.5)) + 0.030 * sin(lf * 11.0 + s) * lf, 0.06 + lf * (0.30 + 0.32 * h.x));
        vec2 pp = rot(p, 0.5 * sin(lf * 11.0 + s));
        float d2 = dot(pp * vec2(1.0, 0.55), pp * vec2(1.0, 0.55));
        float rr = 0.0011 + 0.0009 * h.y;
        col += (c3.rgb * 1.2 * exp(-d2 / (rr * rr)) + c2.rgb * 0.20 * exp(-d2 / (rr * rr * 22.0))) * (1.0 - lf) * smoothstep(0.0, 0.06, lf);
    }
    return col;
}

// ---------------------------------------------------------------- 1: fireworks over a river
vec3 burst(vec2 p, float t, float R, float s, vec3 a, vec3 b, int kind) {
    if (t <= 0.0 || t >= 1.0) return vec3(0.0);
    float ease = 1.0 - pow(1.0 - t, 3.2);
    vec2 g = p + vec2(0.0, 0.16 * t * t * R / 0.2);
    float r = length(g), an = atan(g.y, g.x);
    if (r > R * 1.6) return vec3(0.0);
    vec3 col = vec3(0.0);
    float fade = pow(1.0 - t, 1.3) * smoothstep(0.0, 0.03, t);
    for (int k = 0; k < 4; k++) {
        float z = float(k), n = 34.0 - 7.0 * z;
        float u = an / TAU * n + z * 0.37 + s, id = mod(floor(u), n);
        vec2 h = hash2(vec2(id, s * 3.1 + z * 17.0));
        float ar = (fract(u) - 0.5 - (h.x - 0.5) * 0.45) / n * TAU * r;
        float rr = R * (1.0 - 0.21 * z) * (0.86 + 0.20 * h.y);
        float head = rr * ease, tail = rr * max(ease - (kind == 1 ? 0.62 : 0.30) * (1.0 - 0.55 * t), 0.0);
        float along = clamp((r - tail) / max(head - tail, 1e-4), 0.0, 1.0);
        float dr = r - clamp(r, tail, head);
        float w = 0.00075 + 0.0011 * along;
        float d2 = ar * ar + dr * dr;
        float tw = 0.65 + 0.35 * sin(time * 5.0 * (0.6 + h.x) + h.y * 40.0) * smoothstep(0.4, 0.8, t);
        vec3 c = mix(a, b, smoothstep(0.15, 0.95, z / 3.0 * 0.7 + 0.35 * h.x));
        col += c * exp(-d2 / (w * w)) * (0.12 + 0.88 * along * along) * tw;
        vec2 hp = vec2(r - head, ar);
        col += (vec3(1.0, 0.96, 0.88) * exp(-dot(hp, hp) / 0.0000022) * 0.9 + c * 0.16 * exp(-dot(hp, hp) / 0.00006)) * tw;
    }
    col *= fade * 1.25;
    col += mix(a, vec3(1.0), 0.4) * (0.30 * exp(-dot(p, p) / (R * R * 0.10)) * exp(-t * 7.0) + 0.06 * exp(-dot(p, p) / (R * R * 1.1)) * fade);
    return col;
}
vec3 fwColor(float h) {
    return h < 0.22 ? c3.rgb : h < 0.42 ? c2.rgb : h < 0.60 ? vec3(0.36, 0.72, 1.0) : h < 0.78 ? vec3(1.0, 0.46, 0.28) : vec3(0.46, 0.96, 0.62);
}
vec3 shells(vec2 q, float T, float hz) {
    vec3 col = vec3(0.0);
    for (int i = 0; i < 8; i++) {
        float f = float(i), per = 5.6 + 0.45 * f, ph = T / per + f * 0.618;
        float n = floor(ph), t = fract(ph) * per;
        vec2 h = hash2(vec2(n, f + 11.0)), h2 = hash2(vec2(n, f + 37.0));
        vec2 at = vec2((fract(f * 0.382 + 0.2 + 0.22 * h.x) - 0.5) * 1.45, 0.14 + 0.24 * h.y);
        float R = 0.165 + 0.13 * h2.x;
        // the climb
        if (t < 1.3) {
            float c = t / 1.3, y = mix(hz, at.y, 1.0 - (1.0 - c) * (1.0 - c));
            vec2 p = q - vec2(at.x + 0.0012 * sin(q.y * 60.0), y);
            col += c3.rgb * exp(-p.x * p.x * 500000.0) * smoothstep(-0.10, 0.0, p.y) * step(p.y, 0.0) * (1.0 - c * 0.5) * 0.7;
        }
        vec3 a = fwColor(h2.y), b = fwColor(fract(h2.y + 0.37));
        col += burst(q - at, (t - 1.3) / 4.1, R, n + f * 7.0, a, b, h.x > 0.6 ? 1 : 0);
    }
    return col;
}
// light of the bursts on the town and the smoke
vec3 fwGlow(vec2 q, float T, float hz) {
    vec3 g = vec3(0.0);
    for (int i = 0; i < 8; i++) {
        float f = float(i), per = 5.6 + 0.45 * f, ph = T / per + f * 0.618;
        float n = floor(ph), t = (fract(ph) * per - 1.3) / 4.1;
        if (t <= 0.0 || t > 1.0) continue;
        vec2 h = hash2(vec2(n, f + 11.0)), h2 = hash2(vec2(n, f + 37.0));
        vec2 p = q - vec2((fract(f * 0.382 + 0.2 + 0.22 * h.x) - 0.5) * 1.45, 0.14 + 0.24 * h.y);
        g += fwColor(h2.y) * exp(-dot(p, p) * 9.0) * pow(1.0 - t, 1.6) * smoothstep(0.0, 0.05, t);
    }
    return g;
}
vec3 fwAbove(vec2 q, float T, float hz) {
    vec3 col = cityAbove(q, T, hz, 1.0) * 0.80;
    vec3 g = fwGlow(q, T, hz);
    float y = q.y - hz;
    float sm = fbm(vec2(q.x * 3.0 - T * 0.02, q.y * 4.5));
    col += g * (0.10 + 0.34 * smoothstep(0.42, 0.78, sm)) * smoothstep(0.0, 0.2, y) + g * 0.10;
    // the bursts stand behind the towers
    float sky = smoothstep(0.03, 0.17, y);
    return col + shells(q, T, hz) * sky;
}
vec3 sFireworks(vec2 q, float T) {
    float hz = -0.20;
    if (q.y > hz + 0.004) return fwAbove(q, T, hz);
    if (q.y > hz) { float x = fract(q.x * 22.0) - 0.5; return c0.rgb * 0.8 + vec3(1.0, 0.72, 0.40) * exp(-x * x * 90.0) * 0.9; }
    float dep = hz - q.y, per = 1.0 / (0.05 + dep);
    float w1 = noise(vec2(q.x * 7.0 * (0.4 + per * 0.03), per * 6.0 + T * 0.35)) - 0.5, w2 = noise(vec2(q.x * 26.0, per * 16.0 - T * 0.5)) - 0.5;
    vec3 col = vec3(0.0);
    for (int i = 0; i < 3; i++) {
        float k = float(i) - 1.0;
        vec2 r = vec2(q.x + (w1 * 0.034 + w2 * 0.016) * (0.25 + dep * 3.0), hz + 0.006 + dep * 1.75 + k * (0.006 + dep * 0.07) + w2 * dep * 0.16);
        col += cityAbove(vec2(r.x, max(r.y, hz + 0.005)), T, hz, 0.0) + shells(r, T, hz) * 0.8 * smoothstep(0.03, 0.17, r.y - hz);
    }
    col = col / 3.0 * mix(0.88, 0.55, smoothstep(0.0, 0.30, dep));
    col += fwGlow(vec2(q.x + w1 * 0.06, hz + dep * 1.6), T, hz) * (0.10 + 0.55 * smoothstep(0.08, 0.40, w2 + w1 * 0.4));
    float lamp = fract(q.x * 22.0 + w1 * 0.3) - 0.5;
    col += vec3(1.0, 0.68, 0.36) * exp(-lamp * lamp * 60.0) * 0.30 * exp(-dep * 13.0) * (0.55 + 0.9 * (w2 + 0.5));
    // two moored boats
    for (int i = 0; i < 2; i++) {
        float s = i == 0 ? 0.052 : 0.036;
        vec2 b = (q - (i == 0 ? vec2(-0.42, -0.365) : vec2(0.35, -0.300)) - vec2(0.0, 0.002 * sin(T * 0.7 + float(i)))) / s;
        float hull = max(abs(b.x) - 1.5 - b.y * 0.7, max(b.y - 0.10 * b.x * b.x * 0.5, -b.y - 0.42)) * s;
        float cab = box(b - vec2(-0.25, 0.30), vec2(0.62, 0.30)) * s;
        lay(col, mix(c0.rgb, c1.rgb, 0.35), cab);
        lay(col, vec3(1.0, 0.76, 0.42), max(box(b - vec2(-0.25, 0.34), vec2(0.52, 0.14)) * s, (0.05 - abs(fract(b.x * 2.9) - 0.5) * 0.36) * s));
        lay(col, mix(c0.rgb * 0.8, c1.rgb, 0.25 * smoothstep(-0.2, 0.1, b.y)), hull);
        lay(col, c0.rgb, box(b - vec2(0.55, 0.95), vec2(0.022, 0.95)) * s);
        col += vec3(1.0, 0.70, 0.36) * (0.9 * exp(-dot(b - vec2(0.55, 1.95), b - vec2(0.55, 1.95)) * 90.0) + 0.14 * exp(-dot(b - vec2(-0.1, 0.5), b - vec2(-0.1, 0.5)) * 0.9));
        if (b.y < -0.4) col += vec3(1.0, 0.68, 0.36) * 0.30 * exp(-pow(b.x + 0.2 + w1 * 2.0, 2.0) * 2.4) * exp((b.y + 0.4) * 0.9) * (0.4 + w2 + 0.5);
    }
    return col;
}

// ---------------------------------------------------------------- 2: aurora over a mountain lake
vec3 lakeAbove(vec2 q, float T, float hz) {
    vec3 col = mix(c1.rgb * 1.15, c0.rgb, smoothstep(-0.12, 0.48, q.y));
    if (q.y > hz + 0.02 + peaks(q.x, 43.0, 1.5, 0.30) - 0.004) { if (q.y > -0.05) col += starField(q, T) * smoothstep(-0.05, 0.18, q.y); col += auroraAt(q - vec2(0.0, 0.03), T, c2.rgb, c3.rgb); }
    vec3 sh = mix(c1.rgb, c2.rgb, 0.05), li = mix(vec3(0.66, 0.76, 0.94), c2.rgb, 0.24), haze = mix(c1.rgb * 1.2, c2.rgb, 0.22);
    col = snowRange(col, q, hz + 0.02, 43.0, 1.5, 0.30, sh, li * 0.66, haze, 1.0);
    col = snowRange(col, q, hz - 0.01, 19.0, 2.2, 0.17, sh * 0.8, li * 0.50, haze * 0.85, 1.0);
    for (int i = 0; i < 3; i++) {
        float z = float(i), H = 0.030 + 0.026 * z;
        float side = smoothstep(0.10 + 0.14 * z, 0.60 + 0.10 * z, abs(q.x + 0.06));
        float g = hz + 0.004 + (0.045 + 0.012 * z) * side + 0.010 * noise(vec2(q.x * 7.0, z)) - (i == 0 ? 0.0 : H * 0.18 * (1.0 - smoothstep(0.0, 0.25, side)));
        float r0 = i == 0 ? -1.0 : 0.20 + 0.16 * z;
        float d = spruceClear(q, g, H * 0.36, H, 81.0 + z, -0.06, r0, r0 + 0.25), up = spruceClear(q + vec2(0.0012, 0.004), g, H * 0.36, H, 81.0 + z, -0.06, r0, r0 + 0.25);
        vec3 tc = mix(sh * 0.55, c0.rgb * 0.9, 0.35 + 0.3 * z);
        tc = mix(tc, li * 0.55, smoothstep(-0.002, 0.004, up) * 0.42);
        lay(col, mix(tc, haze, 0.34 - 0.15 * z), min(d, q.y - g - H * 0.16));
        col = mix(col, haze, 0.28 * exp(-abs(q.y - hz - 0.01) * 50.0) * (1.0 - 0.4 * z));
    }
    // a cabin on the shore
    vec2 h = (q - vec2(-0.415, hz + 0.004)) / 0.040;
    if (abs(h.x) < 2.2 && h.y < 3.0) {
        float px = AA / 0.040;
        vec3 lg = mix(vec3(0.055, 0.040, 0.040), vec3(0.20, 0.13, 0.10), smoothstep(0.0, 0.5, fract(h.y * 5.0)));
        col = mix(col, vec3(0.07, 0.06, 0.07), smoothstep(px, -px, box(h - vec2(0.55, 1.45), vec2(0.11, 0.42))));
        col = mix(col, lg, smoothstep(px, -px, box(h - vec2(0.0, 0.45), vec2(1.0, 0.50))));
        float rf = max(abs(h.x) * 0.62 + h.y - 1.72, 0.86 - h.y);
        col = mix(col, li * (0.52 + 0.22 * noise(h * 6.0)), smoothstep(px, -px, rf));
        col = mix(col, lg * 0.8, smoothstep(px, -px, max(abs(h.x) * 0.62 + h.y - 1.54, 0.86 - h.y)));
        col = mix(col, vec3(0.05, 0.035, 0.03), smoothstep(px, -px, box(h - vec2(0.0, 0.36), vec2(0.17, 0.38))));
        for (int i = 0; i < 2; i++) {
            vec2 w = h - vec2(i == 0 ? -0.55 : 0.55, 0.50);
            float wd = box(w, vec2(0.19, 0.18));
            col = mix(col, vec3(1.0, 0.78, 0.42), smoothstep(px, -px, max(wd, 0.03 - min(abs(w.x), abs(w.y)))));
            col += vec3(1.0, 0.60, 0.26) * 0.22 * exp(-max(wd, 0.0) * 3.0);
        }
    }
    vec2 s = q - vec2(-0.393, hz + 0.082);
    if (s.y > 0.0 && s.y < 0.2) col = mix(col, haze * 1.3, 0.34 * gauss(s.x - 0.10 * s.y - 0.010 * sin(s.y * 34.0 - T * 0.5), 0.004 + s.y * 0.10) * smoothstep(0.2, 0.02, s.y));
    return col;
}
vec3 sAuroraLake(vec2 q, float T) {
    float hz = -0.165;
    vec3 col;
    if (q.y > hz) col = lakeAbove(q, T, hz);
    else {
        float dep = hz - q.y, per = 1.0 / (0.04 + dep);
        float w1 = fbm3(vec2(q.x * (3.0 + per * 0.25), per * 4.0 + T * 0.22)) - 0.45, w2 = noise(vec2(q.x * 30.0, per * 13.0 - T * 0.35)) - 0.5;
        float calm = 0.35 + 0.65 * smoothstep(0.35, 0.7, noise(vec2(q.x * 1.6 + T * 0.01, per * 0.35)));
        vec2 r = vec2(q.x + (w1 * 0.022 + w2 * 0.008) * calm * (0.3 + dep * 4.0), hz + 0.002 + dep * 1.02 + (w1 * 0.07 + w2 * 0.05) * dep * calm);
        r.y = max(r.y, hz + 0.001);
        col = lakeAbove(r, T, hz);
        col = mix(col, c0.rgb, 0.10 + 0.50 * smoothstep(0.10, 0.36, dep));
        // light on the ripples, mist over the far water
        col += mix(c2.rgb, c3.rgb, 0.2) * 0.12 * smoothstep(0.12, 0.42, w2 + w1 * 0.8) * calm * exp(-dep * 3.0);
        col = mix(col, mix(c1.rgb * 1.2, c2.rgb, 0.24), 0.30 * exp(-dep * 34.0));
        // stones in the shallows with snow on them
        for (int i = 0; i < 15; i++) {
            vec2 h = hash2(vec2(float(i), 120.0));
            float x = (float(i) + 0.5) / 15.0 - 0.5, y = -0.485 + 0.10 * h.x + 0.22 * x * x;
            vec2 rr = vec2(0.026 + 0.040 * h.y, 0.013 + 0.018 * h.x);
            vec2 p = q - vec2(x * ASP * 1.08 + 0.05 * (h.x - 0.5), y);
            if (abs(p.x) > rr.x * 1.7 || abs(p.y) > rr.y * 2.6) continue;
            col *= 1.0 - 0.60 * smoothstep(0.012, -0.012, ell(p + vec2(0.0, rr.y * 0.75), rr * vec2(1.05, 0.9)));
            float d = max(ell(p, rr) + 0.007 * (fbm3(p * 46.0 + h * 9.0) - 0.5), -p.y - rr.y * 0.42);
            float n = fbm(p * 60.0 + h * 7.0);
            vec3 st = mix(c0.rgb * 0.9, vec3(0.13, 0.16, 0.22), n * clamp(0.5 + p.y / rr.y * 0.6, 0.0, 1.0));
            float sn = smoothstep(0.10, 0.45, p.y / rr.y + 0.5 * (n - 0.5));
            st = mix(st, mix(vec3(0.44, 0.52, 0.66), c2.rgb, 0.24) * (0.62 + 0.45 * n), sn);
            lay(col, st, d);
        }
    }
    return col;
}

// ---------------------------------------------------------------- 3: sky lanterns
// p in units of the lantern's height; warm paper, brighter near the flame
vec4 lantern(vec2 p, float px, float s, float T) {
    if (abs(p.x) > 0.6 || abs(p.y) > 0.75) return vec4(0.0);
    float y = p.y + 0.5;
    float w = mix(0.235, 0.40, smoothstep(0.0, 0.72, y)) * (y > 0.72 ? sqrt(max(1.0 - pow((y - 0.72) / 0.29, 2.0), 0.0)) : 1.0);
    float d = max(abs(p.x) - w, max(-y, y - 1.01));
    float u = p.x / max(w, 0.01), nz = sqrt(max(1.0 - u * u, 0.0));
    float fk = 0.92 + 0.08 * noise(vec2(T * 2.0, s));
    float b = (0.34 + 0.95 * exp(-length((p - vec2(0.0, -0.38)) * vec2(1.4, 1.0)) * 2.1)) * (0.62 + 0.38 * nz) * fk;
    float seam = smoothstep(0.03, 0.0, abs(fract(asin(clamp(u, -1.0, 1.0)) * 1.27 + 0.5) - 0.5));
    b *= (1.0 - 0.20 * seam) * (0.90 + 0.18 * noise(p * vec2(16.0, 9.0) + s));
    vec3 c = mix(c2.rgb * 0.72, c3.rgb, smoothstep(0.38, 1.05, b)) * (0.35 + 0.88 * b);
    c = mix(c, vec3(1.0, 0.95, 0.80), smoothstep(0.16, 0.02, length((p - vec2(0.0, -0.45)) * vec2(0.55, 1.6))) * 0.9);
    c *= 1.0 - 0.55 * smoothstep(0.03, 0.01, abs(y - 0.012));
    return vec4(c, smoothstep(px, -px, d));
}
vec3 lanternsIn(vec3 col, vec2 q, float T, float hz, float mir) {
    for (int i = 0; i < 5; i++) {
        float z = float(i) / 4.0, cell = 0.052 + 0.125 * z * z + 0.03 * z;
        vec2 u = vec2(q.x + 0.010 * sin(T * 0.10 + q.y * 3.0 + float(i)) + float(i) * 0.37, q.y - T * (0.0032 + 0.0075 * z)) / cell;
        u.x += 0.5 * mod(floor(u.y), 2.0);
        vec2 id = floor(u), f = fract(u) - 0.5;
        vec2 h = hash2(id + float(i) * 31.0);
        if (hash(id + 7.0 + float(i)) > 0.58) continue;
        vec2 p = (f - (h - 0.5) * vec2(0.42, 0.36)) * cell;
        float s = cell * (0.17 + 0.09 * h.x) * (0.85 + 0.35 * z);
        float up = smoothstep(hz + 0.01, hz + 0.07 + 0.05 * z, q.y - p.y);
        vec2 lp = rot(p / s, 0.10 * sin(T * 0.5 + h.y * 20.0));
        float win = max(1.0 - dot(p, p) / (cell * cell * 0.090), 0.0);
        win *= win;
        col += c2.rgb * (0.30 * exp(-dot(lp, lp) * 0.75) + 0.10 * exp(-dot(lp, lp) * 0.22)) * win * up * (0.45 + 0.55 * z);
        vec4 l = lantern(lp, AA / s * (1.0 + mir), h.y * 40.0, T);
        col = mix(col, l.rgb * (0.55 + 0.45 * z), l.a * up);
    }
    return col;
}
vec3 lanternAbove(vec2 q, float T, float hz, float mir) {
    float y = q.y - hz;
    vec3 col = mix(mix(c1.rgb, c2.rgb, 0.40), c1.rgb, smoothstep(0.0, 0.24, y));
    col = mix(col, c0.rgb, smoothstep(0.18, 0.66, y));
    col += starField(q, T) * smoothstep(0.15, 0.45, y) * 0.7 * (1.0 - mir);
    float cn = fbm(vec2(q.x * 1.6 + T * 0.004, q.y * 6.0 + 3.0)), cu = fbm(vec2(q.x * 1.6 + T * 0.004, q.y * 6.0 + 2.7));
    col = mix(col, mix(c1.rgb * 0.9, mix(c1.rgb, c2.rgb, 0.65), clamp(0.4 + (cn - cu) * 3.0, 0.0, 1.0)), smoothstep(0.46, 0.74, cn) * 0.55 * smoothstep(0.7, 0.2, y));
    for (int i = 0; i < 3; i++) {
        float z = float(i), g = hz - 0.01 * z + peaks(q.x, 71.0 + z * 6.0, 1.3 + 0.6 * z, 0.17 - 0.05 * z) * (0.45 + 0.9 * abs(q.x - 0.05));
        vec3 m = mix(mix(c1.rgb, c2.rgb, 0.24 - 0.07 * z), c0.rgb, 0.18 + 0.26 * z);
        m = mix(m, mix(c1.rgb, c2.rgb, 0.36), smoothstep(hz + 0.08, hz, q.y) * (0.75 - 0.2 * z));
        lay(col, m, q.y - g);
    }
    // a village on the far shore
    float cell = 0.030, id = floor(q.x / cell);
    vec2 h = hash2(vec2(id, 140.0));
    if (h.x > 0.30 && abs(q.x) < 0.75) {
        vec2 p = vec2((fract(q.x / cell) - 0.5) * cell, y);
        float H = 0.010 + 0.010 * h.y, w = 0.0105;
        lay(col, c0.rgb * 1.1, box(p - vec2(0.0, H * 0.5), vec2(w * 0.85, H * 0.5)));
        lay(col, c0.rgb * 0.8, max(max(abs(p.x) + (p.y - H) * 1.1 - w * 1.25, H - p.y), p.y - H - 0.009));
        vec2 wp = vec2(abs(p.x) - 0.0042, p.y - H * 0.5);
        col += c3.rgb * smoothstep(0.0022, 0.0012, max(abs(wp.x), abs(wp.y) * 0.8)) * 0.95 + c2.rgb * 0.22 * exp(-dot(wp, wp) * 26000.0);
    }
    return lanternsIn(col, q, T, hz, mir);
}
vec3 sLanterns(vec2 q, float T) {
    float hz = -0.215;
    vec3 col;
    if (q.y > hz) col = lanternAbove(q, T, hz, 0.0);
    else {
        float dep = hz - q.y, per = 1.0 / (0.045 + dep);
        float w1 = fbm3(vec2(q.x * (3.0 + per * 0.25), per * 4.5 + T * 0.22)) - 0.45, w2 = noise(vec2(q.x * 28.0, per * 14.0 - T * 0.4)) - 0.5;
        col = vec3(0.0);
        for (int i = 0; i < 2; i++) {
            float k = float(i) * 1.4 - 0.7;
            vec2 r = vec2(q.x + (w1 * 0.034 + w2 * 0.016) * (0.25 + dep * 3.5), hz + 0.002 + dep * 1.35 + k * (0.003 + dep * 0.06) + w2 * dep * 0.14);
            r.y = max(r.y, hz + 0.001);
            col += lanternAbove(r, T, hz, 1.0);
        }
        col = col / 2.0 * mix(0.90, 0.58, smoothstep(0.0, 0.28, dep));
        col += c2.rgb * 0.16 * smoothstep(0.10, 0.42, w2 + w1 * 0.7) * exp(-dep * 5.0);
        // paper lights set on the water
        for (int i = 0; i < 9; i++) {
            vec2 h = hash2(vec2(float(i), 150.0));
            float d0 = 0.030 + 0.215 * h.y, s = 0.010 + d0 * 0.105;
            vec2 at = vec2((float(i) + 0.5 + 0.7 * (h.x - 0.5)) / 9.0 - 0.5, 0.0) * ASP + vec2(0.012 * sin(T * 0.07 + float(i)), hz - d0 + 0.0015 * sin(T * 0.8 + float(i) * 2.0));
            vec2 p = (q - at) / s;
            col += c2.rgb * 0.24 * exp(-dot(p * vec2(0.7, 1.1), p * vec2(0.7, 1.1)) * 0.36);
            if (p.y < 0.0) col += mix(c2.rgb, c3.rgb, 0.5) * 0.55 * exp(-pow(p.x + (w1 + w2) * 2.2, 2.0) * 2.0) * exp(p.y * 0.62) * (0.45 + 1.1 * (w2 + 0.5));
            float bd = box(p - vec2(0.0, 0.62), vec2(0.52 + 0.07 * p.y, 0.62));
            float g = exp(-length((p - vec2(0.0, 0.35)) * vec2(1.0, 0.8)) * 1.4);
            vec3 pc = mix(c2.rgb * 0.85, c3.rgb * 1.05, g) * (0.60 + 0.65 * g);
            pc *= 1.0 - 0.45 * smoothstep(0.07, 0.03, min(abs(abs(p.x) - 0.50), abs(p.x - 0.12)));
            lay(col, pc, bd * s);
            lay(col, vec3(0.13, 0.07, 0.05), box(p - vec2(0.0, -0.02), vec2(0.80, 0.075)) * s);
        }
    }
    return col;
}

// ---------------------------------------------------------------- 4: sakura
float boughs(vec2 q, out float th) {
    // a trunk from the upper left, a second bough from the upper right
    vec2 P[13] = vec2[13](vec2(-1.02, 0.30), vec2(-0.78, 0.300), vec2(-0.56, 0.345), vec2(-0.33, 0.315), vec2(-0.12, 0.350), vec2(0.06, 0.315),
                          vec2(-0.78, 0.300), vec2(-0.66, 0.190), vec2(-0.50, 0.135), vec2(-0.36, 0.150),
                          vec2(1.00, 0.44), vec2(0.78, 0.375), vec2(0.60, 0.395));
    float W[13] = float[13](0.034, 0.027, 0.018, 0.011, 0.006, 0.002, 0.018, 0.012, 0.007, 0.002, 0.018, 0.010, 0.003);
    vec2 w = q + 0.012 * vec2(noise(q * 9.0) - 0.5, noise(q * 9.0 + 5.0) - 0.5);
    float d = 1.0; th = 0.0;
    for (int i = 0; i < 12; i++) {
        if (i == 5 || i == 9) continue;
        float s = tcap(w, P[i], P[i + 1], W[i], W[i + 1]);
        if (s < d) { d = s; th = W[i]; }
    }
    d = min(d, tcap(w, vec2(-0.56, 0.345), vec2(-0.47, 0.440), 0.008, 0.003));
    d = min(d, tcap(w, vec2(-0.33, 0.315), vec2(-0.235, 0.235), 0.006, 0.0015));
    d = min(d, tcap(w, vec2(-0.66, 0.190), vec2(-0.70, 0.075), 0.007, 0.0015));
    d = min(d, tcap(w, vec2(0.78, 0.375), vec2(0.665, 0.275), 0.007, 0.0015));
    return d;
}
void blossom(inout vec3 col, vec2 p, float R, float a, float s, float lit) {
    float r = length(p) / R;
    if (r > 1.1) return;
    float an = atan(p.y, p.x) + a, k = an / TAU * 5.0, f = fract(k) - 0.5;
    float edge = (0.78 + 0.22 * cos(f * 6.0)) * (1.0 - 0.17 * exp(-f * f * 260.0));
    float gap = smoothstep(0.50, 0.44, abs(f) + 0.10 * (1.0 - r) * 0.0);
    float al = smoothstep(edge, edge - 2.0 * AA / R, r) * mix(1.0, gap, smoothstep(0.25, 0.7, r));
    vec3 c = mix(mix(c2.rgb, vec3(0.86, 0.28, 0.50), 0.45), mix(c3.rgb, c2.rgb, 0.30), smoothstep(0.02, 0.62, r));
    c = mix(c, c2.rgb * 1.02, 0.42 * smoothstep(0.62, 1.0, r) * (0.4 + 0.8 * s));
    c *= 0.80 + 0.22 * cos(f * 5.2) - 0.05 * sin(f * 70.0) * r;
    c *= lit;
    float st = smoothstep(0.13, 0.03, abs(fract(an / TAU * 15.0) - 0.5) * r * 3.0) * smoothstep(0.46, 0.38, r) * smoothstep(0.06, 0.12, r);
    c = mix(c, vec3(0.84, 0.30, 0.42) * lit, st * 0.6);
    c = mix(c, vec3(1.0, 0.86, 0.46) * lit, smoothstep(0.055, 0.02, abs(r - 0.42)) * smoothstep(0.22, 0.10, abs(fract(an / TAU * 15.0) - 0.5)));
    col = mix(col, c, al);
}
vec3 sakuraAbove(vec2 q, float T, float hz) {
    float y = q.y - hz;
    vec3 col = mix(mix(c1.rgb, c2.rgb, 0.62), mix(c1.rgb, c2.rgb, 0.16), smoothstep(0.0, 0.28, y));
    col = mix(col, c0.rgb, smoothstep(0.20, 0.72, y));
    col += starField(q, T) * smoothstep(0.14, 0.42, y) * 0.75;
    col = moonAt(col, q - vec2(0.335, 0.195), 0.078, vec3(1.0, 0.94, 0.90));
    float cn = fbm(vec2(q.x * 1.5 + T * 0.005, q.y * 7.0 + 9.0)), cu = fbm(vec2(q.x * 1.5 + T * 0.005 + 0.04, q.y * 7.0 + 9.3));
    col = mix(col, mix(mix(c1.rgb, c2.rgb, 0.3), mix(c2.rgb, c3.rgb, 0.4), clamp(0.4 + (cn - cu) * 3.0, 0.0, 1.0)), smoothstep(0.48, 0.74, cn) * 0.42);
    // the volcano with its snow cap
    float mx = q.x - 0.055, e = abs(mx);
    float h = 0.285 * exp(-e * 3.9) + 0.030 * exp(-e * 1.2) - 0.012;
    h = min(h, 0.222 + 0.006 * noise(vec2(mx * 60.0, 1.0)));
    float dep = h - y;
    if (dep > -0.004) {
        float rk = rockTex(vec2(mx * 15.0 / (0.35 + dep * 2.6), q.y * 5.0));
        float li = clamp(0.40 + mx * 2.6 + (rk - 0.5) * 1.1, 0.0, 1.0);
        vec3 rc = mix(mix(c0.rgb, c1.rgb, 0.75), mix(c1.rgb, c2.rgb, 0.45), li);
        float sn = smoothstep(0.02, -0.02, dep - 0.055 - 0.085 * noise(vec2(mx * 52.0, 3.0)) * (0.6 + 0.4 * rk));
        rc = mix(rc, mix(mix(c1.rgb, c2.rgb, 0.45), c3.rgb * 0.95, li), sn);
        rc = mix(rc, mix(c1.rgb, c2.rgb, 0.60), smoothstep(0.10, 0.0, y) * 0.75);
        lay(col, rc, -dep);
    }
    for (int i = 0; i < 2; i++) {
        float z = float(i), g = hz + 0.012 + 0.030 * (1.0 - z) * noise(vec2(q.x * 3.4, 4.0)) + (0.050 + 0.02 * z) * smoothstep(0.25, 0.95, abs(q.x + 0.1)) ;
        float tr = g + (0.010 + 0.006 * z) * billow(vec2(q.x * (34.0 - 10.0 * z), z + y * 20.0));
        vec3 tc = mix(mix(c1.rgb, c2.rgb, 0.30 - 0.12 * z), c0.rgb, 0.25 + 0.30 * z) * (0.8 + 0.5 * noise(q * vec2(120.0, 90.0)));
        lay(col, mix(tc, mix(c1.rgb, c2.rgb, 0.55), 0.55 * smoothstep(0.03, 0.0, y)), q.y - tr);
    }
    // a pagoda among the trees
    vec2 p = q - vec2(-0.555, hz + 0.040);
    if (abs(p.x) < 0.09 && p.y < 0.25 && p.y > -0.05) {
        for (int i = 0; i < 4; i++) {
            float f = float(i), w = 0.0300 - 0.0045 * f, b = 0.034 * f;
            vec2 l = p - vec2(0.0, b);
            float bd = box(l - vec2(0.0, 0.010), vec2(w * 0.70, 0.013));
            vec3 wd = vec3(0.30, 0.07, 0.08) * (0.7 + 0.5 * step(0.5, fract(l.x * 160.0)));
            wd = mix(wd, vec3(1.0, 0.74, 0.40), step(0.32, abs(fract(l.x / 0.0085) - 0.5) * 1.4) * step(abs(l.y - 0.010), 0.0070) * 0.90);
            lay(col, wd, bd);
            float cv = 0.0200 + 0.010 * pow(abs(l.x) / w, 2.4) * 0.8;
            float rf = max(abs(l.x) - w * (1.42 - 0.55 * clamp((l.y - cv) / 0.013, 0.0, 1.0)), max(cv - l.y, l.y - 0.0355 + 0.010 * abs(l.x) / w));
            lay(col, mix(c0.rgb, mix(c1.rgb, c2.rgb, 0.35), smoothstep(0.018, 0.036, l.y) * (0.6 + 0.4 * step(0.4, fract(l.x * 240.0)))), rf);
        }
        lay(col, mix(c0.rgb, c1.rgb, 0.5), box(p - vec2(0.0, 0.158), vec2(0.0011, 0.026)));
        col += vec3(1.0, 0.60, 0.28) * 0.12 * exp(-dot(p - vec2(0.0, 0.06), p - vec2(0.0, 0.06)) * 420.0);
    }
    return col;
}
vec3 sSakura(vec2 q, float T) {
    float hz = -0.185;
    vec3 col;
    if (q.y > hz) col = sakuraAbove(q, T, hz);
    else {
        float dep = hz - q.y, per = 1.0 / (0.045 + dep);
        float w1 = fbm3(vec2(q.x * (3.0 + per * 0.25), per * 4.0 + T * 0.18)) - 0.45, w2 = noise(vec2(q.x * 30.0, per * 13.0 - T * 0.32)) - 0.5;
        vec2 r = vec2(q.x + (w1 * 0.026 + w2 * 0.010) * (0.3 + dep * 4.0), hz + 0.002 + dep * 1.10 + (w1 + w2) * 0.06 * dep);
        r.y = max(r.y, hz + 0.001);
        col = sakuraAbove(r, T, hz) * mix(0.92, 0.62, smoothstep(0.0, 0.3, dep));
        col += mix(c2.rgb, c3.rgb, 0.5) * 0.12 * smoothstep(0.12, 0.42, w2 + w1 * 0.8) * exp(-dep * 4.0);
        // petals lying on the water
        vec2 u = vec2(q.x * per * 0.42 + T * 0.004, per * 1.9), id = floor(u * 5.0), f = fract(u * 5.0) - 0.5 - (hash2(floor(u * 5.0)) - 0.5) * 0.6;
        float hh = hash(id + 3.0);
        float drift = smoothstep(0.42, 0.66, fbm3(u * 0.9 + 4.0));
        col = mix(col, mix(c2.rgb, c3.rgb, hh) * 0.80, smoothstep(0.16, 0.10, length(rot(f, hh * 6.0) * vec2(0.8, 1.5))) * step(hh, 0.25 + 0.60 * drift) * smoothstep(0.02, 0.08, dep) * 0.85);
    }
    // the boughs near the eye
    vec2 b = q + vec2(0.0, 0.0035 * sin(T * 0.45 + q.x * 2.0) * (1.0 + q.x));
    float th, d = boughs(b, th);
    if (d < 0.09) {
        float n = fbm(vec2(b.x * 26.0, b.y * 95.0)), up = clamp((boughs(b + vec2(0.004, 0.005), th) - d) * 110.0 + 0.45, 0.0, 1.0);
        vec3 bk = mix(vec3(0.060, 0.035, 0.050), mix(vec3(0.34, 0.20, 0.22), c2.rgb, 0.18), up * (0.35 + 0.9 * n));
        lay(col, bk, d + 0.003 * (n - 0.5));
        for (int L = 0; L < 3; L++) {
            float z = float(L), cell = 0.044 + 0.003 * z;
            vec2 u = rot(b, 0.5 * z + 0.2) / cell + z * 3.7, c0_ = floor(u);
            for (int k = 0; k < 9; k++) {
                vec2 id = c0_ + vec2(float(k % 3) - 1.0, float(k / 3) - 1.0), h = hash2(id + z * 13.0);
                vec2 cc = (id + 0.5 + (h - 0.5) * 0.6), pp = (u - cc) * cell;
                float R = 0.0190 + 0.0085 * h.y;
                if (dot(pp, pp) > R * R * 1.25) continue;
                vec2 w = rot((cc - z * 3.7) * cell, -0.5 * z - 0.2);
                float t2, bd = boughs(w, t2);
                float cl = noise(w * 11.0 + 3.0);
                if (bd > 0.016 + 0.052 * smoothstep(0.30, 0.72, cl) || h.x > 0.90) continue;
                col = mix(col, col * 0.62, 0.55 * smoothstep(R * 1.12, R * 0.6, length(pp + vec2(-0.002, 0.004))));
                blossom(col, pp * vec2(1.0, 1.0 + 0.35 * h.x), R, h.x * TAU + 0.05 * sin(T * 0.4 + h.y * 9.0), h.y, 0.62 + 0.16 * z + 0.14 * h.y);
            }
        }
    }
    // falling petals: three depths, the near ones soft
    for (int i = 0; i < 3; i++) {
        float z = float(i), cell = 0.13 + 0.10 * z;
        vec2 u = (q + vec2(T * (0.012 + 0.008 * z) + 0.020 * sin(T * 0.3 + q.y * 5.0 + z), T * (0.020 + 0.013 * z))) / cell + z * 5.3;
        vec2 id = floor(u), h = hash2(id + z * 17.0);
        if (h.x > 0.62) continue;
        vec2 p = (fract(u) - 0.5 - (h - 0.5) * vec2(0.8, 0.5) * vec2(0.7, 1.0)) * cell;
        p = rot(p, h.y * TAU + T * (0.4 + 0.5 * h.x));
        float R = 0.0060 + 0.0042 * z, sq = 0.45 + 0.40 * abs(sin(T * 0.7 + h.y * 20.0)), sf = AA + (i == 2 ? 0.0022 : 0.0);
        float pd = ell(p, vec2(R, R * sq)) ;
        pd = max(pd, 0.0025 - length(p - vec2(R * 1.02, 0.0)));
        col = mix(col, mix(c2.rgb, c3.rgb, 0.35 + 0.5 * p.x / R) * (0.72 + 0.10 * z), smoothstep(sf, -sf, pd) * 0.92);
    }
    return col;
}

// ---------------------------------------------------------------- 5: night train
vec3 trainAbove(vec2 q, float T, float hz) {
    float y = q.y - hz;
    vec2 mp = vec2(-0.40, 0.285);
    vec3 col = mix(mix(c1.rgb, c2.rgb, 0.36), c1.rgb, smoothstep(0.0, 0.32, y));
    col = mix(col, c0.rgb, smoothstep(0.26, 0.76, y));
    col += starField(q, T) * smoothstep(0.18, 0.48, y) * 0.9;
    col = moonAt(col, q - mp, 0.050, vec3(0.96, 0.96, 1.0));
    float cn = fbm(vec2(q.x * 1.6 + T * 0.006, q.y * 6.5 + 2.0)), cu = fbm(vec2(q.x * 1.6 + T * 0.006 - 0.05, q.y * 6.5 + 2.3));
    col = mix(col, mix(c1.rgb, mix(c1.rgb, vec3(0.80, 0.88, 1.0), 0.55), clamp(0.40 + (cn - cu) * 3.4, 0.0, 1.0)), smoothstep(0.46, 0.72, cn) * 0.60);
    vec3 sh = c1.rgb * 0.85, li = vec3(0.62, 0.72, 0.92), haze = mix(c1.rgb, c2.rgb, 0.30);
    col = snowRange(col, q, hz + 0.04, 52.0, 1.4, 0.32, sh, li * 0.80, haze, -1.0);
    col = snowRange(col, q, hz + 0.01, 33.0, 2.0, 0.20, sh * 0.75, li * 0.52, haze * 0.8, -1.0);
    for (int i = 0; i < 2; i++) {
        float z = float(i), H = 0.045 + 0.02 * z, g = hz + 0.050 - 0.03 * z + 0.020 * noise(vec2(q.x * 3.0, z + 8.0));
        float d = min(q.y - g - H * 0.18, spruceRow(q, g, H * 0.34, H, 95.0 + z));
        lay(col, mix(mix(sh * 0.6, c0.rgb, 0.3 + 0.3 * z), haze, 0.40 - 0.2 * z), d);
        col = mix(col, haze, 0.40 * smoothstep(0.07, 0.0, y) * fbm3(vec2(q.x * 4.0 - T * 0.02, y * 12.0 + z)));
    }
    // the train: a locomotive and seven coaches
    float dk = hz + 0.182, per = 34.0, tt = mod(T + 13.0, per) / per;
    float nose = 1.55 - 3.75 * tt;                               // runs to the left
    float x = q.x - nose, cl = 0.205, ty = q.y - dk - 0.005;
    float lights = 0.0;
    if (x > -0.002 && x < cl * 8.0 && ty > -0.004 && ty < 0.050) {
        float ci = floor(x / cl), cx = (fract(x / cl) - 0.5) * cl;
        bool loco = ci < 0.5;
        float hw = cl * 0.487, H = 0.0340;
        float ns = loco ? 0.022 * pow(clamp((ty - 0.010) / 0.024, 0.0, 1.0), 1.4) : 0.0;
        float bd = box(vec2(cx - ns * 0.5, ty - 0.0055 - H * 0.5), vec2(hw - ns * 0.5 - 0.004, H * 0.5 - 0.004)) - 0.004;
        float v = (ty - 0.0055) / H;
        vec3 bc = mix(vec3(0.05, 0.10, 0.20), vec3(0.16, 0.27, 0.44), smoothstep(0.05, 0.95, v)) * (0.85 + 0.15 * smoothstep(0.02, 0.05, abs(fract(cx * 30.0) - 0.5)));
        bc = mix(bc, vec3(0.80, 0.70, 0.48), smoothstep(0.035, 0.02, abs(v - 0.30)) + smoothstep(0.025, 0.012, abs(v - 0.85)) * 0.6);
        bc += vec3(0.60, 0.72, 0.95) * 0.40 * smoothstep(0.90, 1.0, v);
        float wx = cx / 0.0165, wi = floor(wx);
        float wd = box(vec2((fract(wx) - 0.5) * 0.0165, ty - 0.0055 - H * 0.60), vec2(0.0058, 0.0055)) - 0.0010;
        float on = loco ? step(abs(cx + 0.070), 0.022) * 0.7 : step(abs(cx), hw - 0.014);
        vec3 wc = mix(vec3(1.0, 0.70, 0.34), vec3(1.0, 0.90, 0.64), smoothstep(-0.006, 0.006, ty - 0.0055 - H * 0.60)) * (0.80 + 0.25 * hash(vec2(wi, ci)));
        // people at some of the windows
        vec2 pp = vec2((fract(wx) - 0.5) * 0.0165 - 0.0010, ty - 0.0055 - H * 0.53);
        if (hash(vec2(wi, ci + 20.0)) > 0.55) wc = mix(wc, vec3(0.16, 0.08, 0.07), smoothstep(AA, -AA, min(length(pp) - 0.0021, box(pp + vec2(0.0, 0.0040), vec2(0.0034, 0.0022)))) * 0.85);
        bc = mix(bc, wc * 1.05, fill(wd) * step(0.01, on));
        lay(col, bc, bd);
        // bogies, buffers
        float bg = min(length(vec2(abs(abs(cx) - 0.066) - 0.0075, ty - 0.0040)) - 0.0042, box(vec2(abs(cx) - 0.066, ty - 0.0058), vec2(0.014, 0.0014)));
        lay(col, vec3(0.03, 0.035, 0.05), min(bg, box(vec2(abs(cx) - cl * 0.5, ty - 0.0110), vec2(0.004, 0.0014))));
        lights = 1.0;
    }
    // the glow of the windows on the parapet and in the air
    float along = smoothstep(cl, cl + 0.03, x) * smoothstep(cl * 8.0, cl * 8.0 - 0.04, x);
    col += c3.rgb * 0.20 * along * exp(-abs(ty - 0.024) * 32.0) * (1.0 - 0.7 * lights);
    vec2 hl = q - vec2(nose + 0.002, dk + 0.018);
    col += vec3(1.0, 0.95, 0.80) * (exp(-dot(hl, hl) * 90000.0) + 0.42 * exp(-length(hl) * 38.0));
    if (hl.x < 0.0) col += vec3(1.0, 0.92, 0.74) * 0.28 * exp(-pow((hl.y - hl.x * 0.05) / (0.006 - hl.x * 0.13), 2.0)) * exp(hl.x * 4.2);
    // the viaduct: tall stone arches
    float aw = 0.158, ax = (fract(q.x / aw + 0.5) - 0.5) * aw;
    float wall = q.y - dk;
    if (wall < 0.012) {
        float pier = aw * 0.5 - 0.0165 - clamp(-wall, 0.0, 0.2) * 0.020;
        float sp = dk - 0.018 - pier;                             // springing line
        float hole = q.y > sp ? length(vec2(ax, q.y - sp)) - pier : abs(ax) - pier;
        float vd = max(wall, -hole);
        float row = floor(q.y / 0.0070);
        vec2 br = vec2(fract(q.x / 0.0135 + 0.5 * mod(row, 2.0)), fract(q.y / 0.0070));
        float st = hash(vec2(floor(q.x / 0.0135 + 0.5 * mod(row, 2.0)), row));
        vec3 sc = mix(c1.rgb * 0.62, vec3(0.44, 0.50, 0.64), 0.34 + 0.42 * smoothstep(0.02, -0.02, (abs(ax) - aw * 0.5) * sign(ax)) * 0.6 + 0.20 * st);
        sc *= (0.72 + 0.28 * smoothstep(0.0, 0.16, min(br.x, br.y))) * (0.72 + 0.5 * fbm3(q * 42.0));
        // voussoirs round the arch
        if (q.y > sp && hole < 0.0085) sc = mix(sc, vec3(0.50, 0.56, 0.70) * (0.55 + 0.4 * step(0.12, fract(atan(q.y - sp, ax) * 7.0))), 0.55);
        sc = mix(sc, haze, smoothstep(0.09, 0.0, y) * 0.40);
        sc += c3.rgb * 0.16 * along * exp(wall * 60.0);
        lay(col, sc, vd);
        // the soffit: the inner side seen in shadow
        if (hole < 0.0) { float in_ = q.y > sp ? length(vec2(ax + 0.007, q.y - sp + 0.003)) - pier : abs(ax + 0.007) - pier; lay(col, mix(c0.rgb, c1.rgb, 0.35) * (0.7 + 0.4 * fbm3(q * 50.0)), -min(in_, 1.0)); }
        lay(col, mix(c1.rgb, vec3(0.62, 0.68, 0.82), 0.45) * (0.8 + 0.3 * st), box(vec2(q.x, wall - 0.0010), vec2(3.0, 0.0038)));
    }
    // wooded slopes at both ends hold the bridge
    for (int i = 0; i < 2; i++) {
        float z = float(i), e = abs(q.x + 0.03) - 0.60 - 0.06 * z, g = hz - 0.03 + 0.62 * max(e, -0.05) + 0.014 * noise(vec2(q.x * 13.0, z)) - 0.02 * z, H = 0.095 + 0.03 * z;
        if (e < -0.06) continue;
        float d = min(q.y - g - H * 0.10, spruceRow(q, g, H * 0.33, H, 105.0 + z)), up = spruceRow(q + vec2(-0.0018, 0.003), g, H * 0.33, H, 105.0 + z);
        vec3 tc = mix(c0.rgb * 1.05, c1.rgb * 0.55, 0.45 - 0.35 * z);
        lay(col, tc + li * 0.13 * smoothstep(-0.001, 0.004, up), d);
    }
    return col;
}
vec3 sTrain(vec2 q, float T) {
    float hz = -0.225;
    if (q.y > hz) return trainAbove(q, T, hz);
    float dep = hz - q.y, per = 1.0 / (0.045 + dep);
    float w1 = fbm3(vec2(q.x * (3.0 + per * 0.25), per * 4.0 + T * 0.20)) - 0.45, w2 = noise(vec2(q.x * 30.0, per * 13.0 - T * 0.36)) - 0.5;
    vec2 r = vec2(q.x + (w1 * 0.024 + w2 * 0.010) * (0.3 + dep * 4.0), hz + 0.002 + dep * 1.12 + (w1 + w2) * 0.08 * dep);
    r.y = max(r.y, hz + 0.001);
    vec3 col = trainAbove(r, T, hz) * mix(0.90, 0.62, smoothstep(0.0, 0.27, dep));
    col += mix(c2.rgb, vec3(0.8, 0.9, 1.0), 0.5) * 0.12 * smoothstep(0.12, 0.42, w2 + w1 * 0.8) * (exp(-dep * 6.0) + gauss(q.x + 0.40 + w1 * 0.1, 0.10));
    col = mix(col, mix(c1.rgb, c2.rgb, 0.30), 0.30 * exp(-dep * 36.0));
    // reeds on the near bank
    for (int k = -2; k <= 2; k++) {
        float cell = 0.0125, id = floor(q.x / cell) + float(k);
        vec2 h = hash2(vec2(id, 160.0));
        float e = smoothstep(0.20, 0.85, abs((id + 0.5) * cell + 0.05)), H = (0.012 + 0.100 * e) * (0.4 + 0.8 * h.x);
        float v = (q.y + 0.505) / H;
        if (v < 0.0 || v > 1.25) continue;
        float x = q.x - (id + 0.5 + (h.y - 0.5)) * cell - (0.020 * (h.y - 0.5) + 0.0035 * sin(T * 0.6 + id * 0.3)) * v * v;
        lay(col, mix(c0.rgb * 0.7, mix(c1.rgb, vec3(0.30, 0.36, 0.42), 0.35), v * 0.6), max(abs(x) - 0.0011 * (1.15 - v), (v - 1.0) * H));
        if (h.x > 0.62) lay(col, vec3(0.10, 0.070, 0.060), box(vec2(x, (v - 0.90) * H), vec2(0.0010, 0.0065)) - 0.0010);
    }
    return col;
}

// ---------------------------------------------------------------- 6: black hole (rays bent step by step)
vec3 sHole(vec2 q, float T) {
    // the camera a little above the plane of the disk; the unit is the radius of the horizon
    float el = 0.135;
    vec3 ro = vec3(0.0, sin(el) * 15.0, -cos(el) * 15.0);
    vec3 fw = normalize(-ro), rt = vec3(1.0, 0.0, 0.0), up = cross(fw, rt);
    vec2 s = rot(q - vec2(0.0, 0.01), -0.16);
    vec3 rd = normalize(fw * 1.10 + rt * s.x + up * s.y);
    vec3 p = ro, v = rd;
    vec3 hv = cross(p, v);
    float h2 = dot(hv, hv);
    vec3 col = vec3(0.0);
    float a = 1.0;
    bool fell = false;
    // straight up to the sphere where bending matters
    float b0 = dot(p, v), dd = b0 * b0 - dot(p, p) + 121.0;
    if (dd > 0.0) {
        p += v * max(-b0 - sqrt(dd), 0.0);
        for (int i = 0; i < 74; i++) {
            float r2 = dot(p, p), r = sqrt(r2);
            if (r < 1.0) { fell = true; break; }
            if (r > 11.2 && dot(p, v) > 0.0) break;
            float st = clamp(0.11 * (r - 0.55), 0.055, 0.62);
            st = min(st, max(abs(p.y / (abs(v.y) + 1e-3)) * 0.55 + 0.05, 0.05));
            vec3 np = p + v * st;
            v += -1.5 * h2 * p / (r2 * r2 * r) * st;
            if (np.y * p.y < 0.0) {
                vec3 c = mix(p, np, p.y / (p.y - np.y));
                float R = length(c.xz);
                if (R > 2.5 && R < 9.6) {
                    float an = atan(c.z, c.x), om = 2.3 / pow(R, 1.5);
                    // gas sheared by the rotation: two phases cross-fade so it never winds up
                    float dn = 0.0;
                    for (int k = 0; k < 2; k++) {
                        float ph = fract(T / 26.0 + 0.5 * float(k)), t = (ph - 0.5) * 26.0;
                        vec2 u = rot(c.xz, om * t * 1.3);
                        float ring = fbm(vec2(R * 3.6 + 9.0 * float(k), 1.5)) ;
                        float sp = fbm(u * 0.85 + float(k) * 7.0), fi = fbm3(vec2(R * 9.0, 2.2) + u * 0.9);
                        dn += (1.0 - abs(ph * 2.0 - 1.0)) * (0.20 + 1.15 * ring * (0.35 + 1.1 * sp) * (0.55 + 0.9 * fi));
                    }
                    float pr = smoothstep(2.5, 3.1, R) * smoothstep(9.6, 5.0, R);
                    float beta = 0.62 / sqrt(max(R - 1.0, 0.6)) * 1.25;
                    float dop = 1.0 / (1.0 + beta * dot(normalize(vec3(-c.z, 0.0, c.x)), normalize(v)));
                    dop = pow(dop, 2.1);
                    float tp = pow(3.0 / R, 0.85);
                    vec3 hc = mix(c2.rgb * vec3(0.85, 0.52, 0.40), c2.rgb, smoothstep(0.35, 0.60, tp));
                    hc = mix(hc, c3.rgb, smoothstep(0.58, 0.98, tp * mix(0.88, 1.10, clamp(dop - 0.5, 0.0, 1.0))));
                    float em = pr * dn * (0.25 + 1.30 * tp * tp) * dop;
                    col += a * hc * em * 0.62;
                    a *= 1.0 - clamp(pr * dn * 0.80, 0.0, 0.88);
                }
            }
            p = np;
        }
    }
    if (!fell) {
        // the sky in the bent direction
        vec3 d = normalize(v);
        vec2 sk = vec2(d.x, d.y) / (abs(d.z) + 0.6) * 1.9;
        vec3 bg = c0.rgb + starField(sk + 0.3, T) * 0.9;
        vec2 m = rot(sk, 0.5);
        float bn = gauss(m.y + 0.15 * (fbm3(m * 2.0) - 0.5), 0.30);
        bg += mix(c1.rgb, c2.rgb, 0.16) * bn * smoothstep(0.30, 0.85, fbm(m * 3.0 + 2.0)) * 1.1;
        col += a * bg;
    }
    col += c2.rgb * 0.055 * exp(-length(q * vec2(1.0, 1.7)) * 3.2);
    return 1.12 * col / (1.0 + 0.34 * col);
}

// ---------------------------------------------------------------- 7: hyperspace
vec3 sWarp(vec2 q, float T) {
    q -= vec2(0.02 * sin(T * 0.11), 0.015 * cos(T * 0.13));
    float r = length(q), an = atan(q.y, q.x);
    vec2 dir = q / max(r, 1e-4);
    float lr = log(max(r, 0.004));
    // clouds of gas streaming past
    vec2 u = dir * 1.6 + vec2(lr * 0.75 - T * 0.16, 3.0);
    float g1 = fbm(u * 1.5 + 0.5 * vec2(noise(dir * 2.0 + 4.0), lr * 0.4)), g2 = fbm(vec2(lr * 1.1 - T * 0.24, 7.0) + dir * 3.4);
    vec3 col = c0.rgb + mix(c1.rgb, c2.rgb, smoothstep(0.40, 0.80, g2)) * smoothstep(0.34, 0.86, g1) * (0.55 + 0.35 * g2) * smoothstep(0.02, 0.45, r);
    col += vec3(0.50, 0.22, 0.72) * 0.22 * smoothstep(0.48, 0.82, g2) * smoothstep(0.1, 0.6, r);
    // streaks: each ray carries stars of its own speed
    for (int i = 0; i < 7; i++) {
        float f = float(i), n = 46.0 + 27.0 * f;
        float x = an / TAU * n + f * 0.31, id = mod(floor(x), n);
        vec2 h = hash2(vec2(id, 7.0 + f)), h2 = hash2(vec2(id, 47.0 + f));
        float off = (fract(x) - 0.5 - (h.x - 0.5) * 0.7) / n * TAU * r;
        float t = fract(T * (0.10 + 0.13 * h.y) + h2.x);
        float hd = 0.030 * exp(t * 3.9), tl = hd / (1.35 + 0.75 * h2.y);
        if (r > hd + 0.01 || r < tl * 0.8) continue;
        float al = clamp((r - tl) / (hd - tl), 0.0, 1.0);
        float w = (0.0005 + 0.0019 * hd) * (0.5 + 0.8 * h.x) * (0.35 + 0.65 * al);
        float b = exp(-off * off / (w * w)) * al * al * smoothstep(hd + 0.004, hd, r) * smoothstep(0.0, 0.15, t);
        vec3 sc = h2.y < 0.62 ? mix(c2.rgb, c3.rgb, al) : h2.y < 0.86 ? mix(c1.rgb * 2.0, c2.rgb, al) : mix(vec3(0.75, 0.40, 1.0), vec3(1.0, 0.86, 0.95), al);
        col += sc * b * (0.60 + 0.55 * h.y);
        col += sc * 0.07 * exp(-off * off / (w * w * 34.0)) * al * smoothstep(hd + 0.02, hd, r);
    }
    // the light ahead
    float ray = noise(vec2(an * 9.0 / 3.14159 * 2.0, T * 0.25)) * 0.0 + fbm3(dir * 7.0 + T * 0.10);
    col += c2.rgb * (0.30 * exp(-r * 6.5) * (0.55 + 0.9 * ray)) + c3.rgb * (0.62 * exp(-r * r * 900.0) + 0.24 * exp(-r * 22.0));
    return col;
}
void main() {
    vec2 uv = qt_TexCoord0;
    ASP = size.x / max(size.y, 1.0);
    vec2 q = vec2((uv.x - 0.5) * ASP, 0.5 - uv.y);
    AA = 1.0 / max(size.y, 1.0);
    float T = time;
    int m = int(mode + 0.5);
    vec3 col;
    if (m == 0) col = sFire(q, T);
    else if (m == 1) col = sFireworks(q, T);
    else if (m == 2) col = sAuroraLake(q, T);
    else if (m == 3) col = sLanterns(q, T);
    else if (m == 4) col = sSakura(q, T);
    else if (m == 5) col = sTrain(q, T);
    else if (m == 6) col = sHole(q, T);
    else col = sWarp(q, T);

    col *= 1.0 + 0.08 * opt.w;
    vec2 p = vec2(q.x / ASP, q.y);
    col *= mix(1.0, 1.0 - 1.2 * dot(p, p), opt.y);
    col *= opt.z;
    // fixed sub-LSB dither: dark gradients don't band
    col += (hash(gl_FragCoord.xy) + hash(gl_FragCoord.xy + 17.3) - 1.0) / 255.0;
    fragColor = vec4(clamp(col, 0.0, 1.0), 1.0) * qt_Opacity;
}
