#version 440
// Landscape live wallpapers (presets with shader: "scenic"). Same uniform block as live.frag.
// Coordinates: q with y UP, height = 1, x = +-aspect / 2; T = seconds (tempo-scaled).
// mode 0 Milky Way over a mountain lake, 1 nebula, 2 spiral galaxy, 3 ocean at sunset, 4 meadow, 5 forest in
// the mist, 6 rain on a window, 7 cabin in the snow, 8 fireflies in a forest, 9 Earth from orbit, 10 city by
// the water, 11 threads of light (music lifts them), 12 thunderstorm at sea, 13 above the clouds (follows the
// sun), 14 synthwave.
// c0 = shadow, c1..c3 = towards the light. opt = stars, vignette, brightness, music energy.
// sun (mode 13) = x, y from the top (0..1), disc size, strength (< 0 = moon).
// Nothing strobes: lightning is rare, soft and local.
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
    if (y < -0.05 || y > 1.02) return 1.0;
    float tier = fract(y * 8.0 + 0.15 * seed);
    float w = H * 0.21 * pow(max(1.0 - y, 0.0), 0.85) * (0.52 + 0.48 * (1.0 - tier));
    w += H * 0.012 * (noise(vec2(p.x * 90.0 / H * 0.2, p.y * 60.0 / H * 0.3) + seed) - 0.5);
    float d = abs(p.x) - w;
    if (y < 0.07) d = abs(p.x) - H * 0.014;
    return d * 0.8;
}
// a row of spruces on the line ground(x); returns the distance to the nearest
float spruceRow(vec2 q, float gy, float cell, float H, float seed) {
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

// ---------------------------------------------------------------- 0: Milky Way over a mountain lake
vec3 milkySky(vec2 q, float T, float hz) {
    float up = clamp((q.y - hz) / (0.5 - hz), 0.0, 1.0);
    vec3 col = mix(c1.rgb * 1.15, c0.rgb, smoothstep(0.0, 0.85, up));
    col += c3.rgb * 0.30 * exp(-up * 7.0) * (0.7 + 0.5 * gauss(q.x - 0.25, 0.7));
    vec2 b = rot(q - vec2(0.16, 0.12), -1.02);
    float warp = fbm3(b * 3.0 + 4.0) - 0.5;
    float y = b.y + warp * 0.09;
    float core = gauss(b.x + 0.12, 0.46);
    float band = gauss(y, 0.125 + 0.05 * core);
    float cl = fbm(b * vec2(4.2, 6.5) + warp * 1.4);
    float fine = fbm(b * 13.0 + 7.0);
    float dust = smoothstep(0.42, 0.72, fbm(b * vec2(4.0, 9.0) + vec2(3.0, 8.0) + warp * 2.2)) * gauss(y - 0.012, 0.065);
    float g = band * (0.25 + 1.25 * cl * cl + 0.5 * fine * fine);
    vec3 mw = mix(c2.rgb, c3.rgb, clamp(core * 0.75 + (cl - 0.5) * 0.7, 0.0, 1.0));
    col += mw * g * (0.55 + 0.75 * core);
    col *= 1.0 - 0.72 * dust * (0.5 + 0.5 * core);
    float fade = smoothstep(0.0, 0.28, up);
    col += starField(q, T) * fade * (0.75 + 0.6 * band);
    col += starLayer(q + 1.3, 130.0, 0.55 * band, T) * fade * 0.9;
    // a meteor now and then
    float k = floor(T / 17.0), t = fract(T / 17.0) * 17.0;
    vec2 s = vec2((hash(vec2(k, 1.0)) - 0.4) * 1.1, 0.42 - 0.14 * hash(vec2(k, 2.0))), dir = normalize(vec2(-1.0, -0.42));
    vec2 m = q - s - dir * t * 0.75;
    float al = dot(m, -dir), ac = abs(dot(m, vec2(-dir.y, dir.x)));
    if (t < 1.2) col += vec3(0.9, 0.95, 1.0) * smoothstep(0.16, 0.0, al) * step(0.0, al) * exp(-ac * ac / (AA * AA * 1.6)) * sin(t / 1.2 * 3.14159);
    return col;
}
vec3 milkyLand(vec2 q, float T, float hz) {
    vec3 col = milkySky(q, T, hz);
    vec3 haze = mix(c1.rgb, c3.rgb, 0.16);
    for (int i = 0; i < 3; i++) {
        float z = float(i);
        float amp = 0.27 - 0.075 * z;
        float dip = 0.55 + 0.45 * smoothstep(0.05, 0.75, abs(q.x - 0.12 + 0.1 * z));
        float h = hz + peaks(q.x, 2.0 + z * 4.0, 1.25 + 0.5 * z, amp) * dip - 0.055 + 0.02 * z;
        float d = q.y - h;
        vec3 m = mix(haze * 0.62, c0.rgb * 0.75, 0.30 + 0.33 * z);
        float rock = peaks(q.x + d * 0.5, 9.0 + z, 7.0, 1.0);
        m *= 0.80 + 0.45 * rock * smoothstep(-0.12, 0.0, d);
        m = mix(m, haze * 0.72, 0.5 * exp(-(q.y - hz) / (0.035 + 0.01 * z)) * (1.0 - 0.28 * z));
        col = mix(col, m, fill(d));
    }
    return col;
}
vec3 sMilky(vec2 q, float T) {
    float hz = -0.23;
    vec3 col;
    if (q.y > hz) col = milkyLand(q, T, hz);
    else {
        float dep = hz - q.y;
        vec2 r = vec2(q.x, hz + dep * 1.02);
        float amp = 0.004 + dep * 0.05;
        r.x += (noise(vec2(q.x * 9.0, dep * 90.0 / (0.25 + dep * 2.2) - T * 0.22)) - 0.5) * amp;
        r.y += (noise(vec2(q.x * 5.0 + 7.0, dep * 120.0 / (0.25 + dep * 2.2) + T * 0.3)) - 0.5) * amp * 0.8;
        col = milkyLand(r, T, hz) * mix(vec3(0.72), vec3(0.42, 0.5, 0.6), smoothstep(0.0, 0.27, dep));
        col += c3.rgb * 0.05 * exp(-dep * 70.0);
    }
    // the near shore: grass and spruces at the sides
    float side = smoothstep(0.28, 0.9, abs(q.x + 0.05));
    float g = -0.5 + 0.015 + 0.10 * side * side + 0.008 * noise(vec2(q.x * 30.0, 1.0));
    float d = min(q.y - g, spruceRow(q, g, 0.075, 0.30 * side * side, 3.0));
    return mix(col, c0.rgb * 0.45, fill(d));
}

// ---------------------------------------------------------------- 1: nebula
vec3 sNebula(vec2 q, float T) {
    vec2 p = rot(q, 0.35) * 1.75 + vec2(1.7, 0.4);
    float t = T * 0.012;
    vec2 w = vec2(fbm(p + t), fbm(p + vec2(5.2, 1.3) - t));
    vec2 r = vec2(fbm(p + 2.6 * w + vec2(1.7, 9.2)), fbm(p + 2.6 * w + vec2(8.3, 2.8) + t));
    float f = fbm(p + 2.4 * r);
    vec2 c = q - vec2(0.16, 0.05);
    float lit = exp(-dot(c, c) * 3.2);
    float body = smoothstep(0.30, 0.80, f + 0.24 * lit);
    vec3 col = c0.rgb;
    col += c1.rgb * smoothstep(0.25, 0.8, f) * 0.85;
    col += c2.rgb * body * (0.35 + 1.25 * lit) * smoothstep(0.35, 0.75, r.x);
    col += mix(c3.rgb, c2.rgb, 0.25) * pow(body, 2.0) * lit * 1.05 * smoothstep(0.35, 0.7, w.y + 0.12);
    // glowing rims where the gas folds, dark pillars in front
    float rim = 1.0 - abs(fbm(p * 2.1 + 3.0 * r) * 2.0 - 1.0);
    col += c3.rgb * pow(clamp(rim, 0.0, 1.0), 9.0) * lit * body * 0.6;
    float dust = smoothstep(0.50, 0.70, fbm(p * 1.55 + 1.9 * w + 13.0));
    col = mix(col, c0.rgb * 0.7, dust * 0.72);
    col += starField(q, T) * (1.0 - 0.75 * dust) * 0.95;
    // the young cluster that lights it
    for (int i = 0; i < 7; i++) {
        vec2 s = c - (hash2(vec2(float(i), 4.0)) - 0.5) * vec2(0.34, 0.26);
        float b = 0.35 + 0.65 * hash(vec2(float(i), 9.0));
        float d2 = dot(s, s);
        col += vec3(0.86, 0.92, 1.0) * b * (exp(-d2 / (AA * AA * 5.0 * b + 0.0000022)) + 0.000035 / (d2 + 0.00006));
        vec2 a = abs(s);
        float sp = exp(-a.y / (AA * 0.9)) * exp(-a.x * 60.0 / b) + exp(-a.x / (AA * 0.9)) * exp(-a.y * 60.0 / b);
        col += vec3(0.8, 0.9, 1.0) * sp * 0.4 * b;
    }
    return 1.0 - exp(-col * 1.35);
}

// ---------------------------------------------------------------- 2: spiral galaxy
vec3 sGalaxy(vec2 q, float T) {
    vec3 col = c0.rgb + c1.rgb * 0.07 * fbm3(q * 2.0) + starField(q, T) * 0.8;
    vec2 p = rot(q - vec2(0.02, 0.0), 0.42);
    p.y /= 0.46;
    float r = length(p) + 1e-4;
    vec2 pr = rot(p, T * 0.012);
    float a = atan(pr.y, pr.x);
    float n = fbm(pr * 5.0 + 3.0), n2 = fbm(pr * 14.0 + 9.0);
    float ph = 2.0 * (a - 2.65 * log(r + 0.035)) + (n - 0.5) * 2.3;
    float arm = pow(0.5 + 0.5 * cos(ph), 2.2);
    float arm2 = pow(0.5 + 0.5 * cos(ph * 2.0 + 1.6), 3.0) * 0.32;
    float disc = exp(-r * 3.4) * smoothstep(0.98, 0.45, r);
    float lum = disc * (0.22 + 1.9 * arm * (0.45 + n2) + arm2);
    vec3 tone = mix(c3.rgb, c2.rgb, smoothstep(0.05, 0.34, r));
    tone = mix(tone, c1.rgb * 1.5, smoothstep(0.35, 0.85, r));
    col += tone * lum * 1.55;
    // dust on the inner edge of the arms, pink nurseries along them
    float lane = pow(0.5 + 0.5 * cos(ph + 0.95), 5.0) * smoothstep(0.35, 0.65, n2 + 0.12) * smoothstep(0.04, 0.12, r) * smoothstep(0.8, 0.35, r);
    col *= 1.0 - 0.68 * lane;
    float knots = smoothstep(0.66, 0.86, noise(pr * 38.0)) * arm * smoothstep(0.10, 0.22, r) * smoothstep(0.75, 0.4, r);
    col += vec3(1.0, 0.36, 0.52) * knots * 0.42 * exp(-r * 1.6);
    // stars that turn with it
    col += starLayer(pr, 70.0, 0.75 * arm * smoothstep(0.95, 0.3, r), T) * 0.75 + starLayer(pr + 5.0, 120.0, 0.8 * arm * smoothstep(0.85, 0.2, r), T) * 0.6;
    // the bulge, rounder than the disc
    vec2 b = rot(q - vec2(0.02, 0.0), 0.42); b.y /= 0.74;
    float br = length(b);
    col += c3.rgb * (0.95 * exp(-br * br / 0.0019) + 0.55 * exp(-br * 15.0) + 0.10 * exp(-br * 5.0));
    return 1.0 - exp(-col * 1.25);
}

// ---------------------------------------------------------------- 3: ocean at sunset
const vec2 SUNP = vec2(0.24, 0.045);
vec3 duskSky(vec2 q, float T, float hz) {
    float y = max(q.y - hz, 0.0);
    vec3 col = mix(c3.rgb * 0.92, c2.rgb, smoothstep(0.0, 0.20, y));
    col = mix(col, c1.rgb, smoothstep(0.10, 0.46, y));
    col = mix(col, c0.rgb * 1.6, smoothstep(0.36, 0.80, y));
    vec2 s = q - SUNP;
    float d = length(s);
    col += c3.rgb * (0.42 * exp(-d * 6.5) + 0.22 * exp(-d * 2.2));
    // long clouds in perspective, lit from below
    vec2 u = vec2(q.x / (y + 0.16), 1.0 / (y + 0.16));
    u = u * vec2(0.55, 1.05) + vec2(T * 0.008, 0.0);
    float n = fbm(u + 1.3), n2 = fbm(u + vec2(0.10, 0.16) + 1.3);
    float cl = smoothstep(0.47, 0.74, n) * smoothstep(0.01, 0.10, y);
    float under = clamp((n - n2) * 4.0 + 0.45, 0.0, 1.0);
    vec3 cc = mix(mix(c1.rgb, c0.rgb, 0.35), mix(c3.rgb, c2.rgb, 0.35) * 1.1, under * exp(-d * 1.1));
    col = mix(col, cc, cl * 0.82);
    col += vec3(1.0, 0.90, 0.70) * smoothstep(0.036, 0.036 - AA * 2.5, d) * 0.85 * (1.0 - cl * 0.5);
    return col;
}
float swell(vec2 p, float T, int n) {
    float h = 0.0, a = 0.5, f = 0.75, w = 0.0;
    vec2 dir = vec2(0.30, 0.95);
    for (int i = 0; i < 9; i++) {
        if (i >= n) break;
        float x = dot(dir, p) * f + T * sqrt(f) * 0.95 + float(i) * 1.7;
        float s = exp(sin(x) - 1.0);
        h += a * s; w += a;
        p += dir * s * cos(x) * a * 0.22;
        dir = rot(dir, float(i) * 1.13 + 0.9);
        dir.y = abs(dir.y) * 0.7 + 0.3 * dir.y;
        dir = normalize(dir);
        f *= 1.62; a *= 0.60;
    }
    return h / w;
}
vec3 sOcean(vec2 q, float T) {
    float hz = -0.04;
    if (q.y > hz) return duskSky(q, T, hz);
    vec3 rd = normalize(vec3(q.x, q.y - hz, 0.85));
    // the camera 1.35 over the mean level, crests up to 0.8 (three steps settle on the surface)
    float H = 1.35, am = 0.62;
    float t = H / -rd.y;
    for (int i = 0; i < 5; i++) {
        vec2 p = rd.xz * t;
        float y = am * (swell(p, T, 5) - 0.45) * exp(-t * 0.02);
        t = mix(t, (H - y) / -rd.y, 0.7);
    }
    vec2 p = rd.xz * t;
    float far = exp(-t * 0.022);
    float e = 0.012 + 0.0035 * t;
    float h0 = swell(p, T, 9), hx = swell(p + vec2(e, 0.0), T, 9), hy = swell(p + vec2(0.0, e), T, 9);
    vec3 n = normalize(vec3(-(hx - h0) / e * am * far, 1.0, -(hy - h0) / e * am * far));
    float fr = 0.03 + 0.97 * pow(1.0 - max(dot(n, -rd), 0.0), 5.0);
    vec3 r = reflect(rd, n);
    r.y = abs(r.y);
    vec2 rq = vec2(r.x / max(r.z, 0.25) * 0.85, hz + min(r.y / max(r.z, 0.25) * 0.85, 0.75));
    float ry = rq.y - hz;
    vec3 sky = mix(c3.rgb * 0.85, c2.rgb, smoothstep(0.0, 0.20, ry));
    sky = mix(sky, c1.rgb, smoothstep(0.10, 0.46, ry));
    sky = mix(sky, c0.rgb * 1.6, smoothstep(0.36, 0.75, ry));
    vec3 deep = mix(c0.rgb * 0.75, c1.rgb * 0.45, 0.5);
    // light through the crests
    vec3 body = deep + mix(c1.rgb, c3.rgb, 0.25) * 0.42 * pow(h0, 2.0) * far;
    vec3 col = mix(body, sky, clamp(fr, 0.0, 1.0));
    vec2 ds = (rq - SUNP) * vec2(1.0, 0.42);
    col += vec3(1.0, 0.72, 0.42) * (1.1 * exp(-dot(ds, ds) * 260.0) + 0.20 * exp(-dot(ds, ds) * 22.0)) * (0.35 + 0.65 * fr);
    float foam = smoothstep(0.70, 0.90, h0) * smoothstep(0.40, 0.75, fbm3(p * 5.0)) * far;
    col = mix(col, mix(c2.rgb, vec3(1.0, 0.9, 0.8), 0.5), foam * 0.35);
    return mix(col, c3.rgb * 0.80 + c2.rgb * 0.10, smoothstep(0.022, 0.0, hz - q.y) * 0.75);
}

// ---------------------------------------------------------------- 4: meadow at sunset
vec3 sMeadow(vec2 q, float T) {
    vec2 s = q - vec2(-0.26, 0.015);
    float d = length(s);
    float y = q.y + 0.10;
    vec3 col = mix(c3.rgb, c2.rgb, smoothstep(0.0, 0.26, y));
    col = mix(col, c1.rgb, smoothstep(0.16, 0.62, y));
    float cl = smoothstep(0.46, 0.78, fbm(vec2(q.x * 1.5 + T * 0.006, q.y * 6.5 + 2.0)));
    col = mix(col, mix(c1.rgb * 0.9, c3.rgb * 1.1, exp(-d * 2.0)), cl * 0.42 * smoothstep(0.0, 0.2, y));
    col += c3.rgb * (0.55 * exp(-d * 5.0) + 0.16 * exp(-d * 1.8));
    col = min(col, vec3(1.0, 0.86, 0.72));
    col = mix(col, vec3(1.25, 1.18, 1.0), smoothstep(0.044, 0.044 - AA * 3.0, d));
    // hills in the haze, one behind another
    for (int i = 0; i < 4; i++) {
        float z = float(i);
        float h = -0.055 - 0.040 * z + (0.075 - 0.012 * z) * (noise(vec2(q.x * (1.5 + 0.4 * z) + z * 7.3, z)) - 0.35);
        vec3 hc = mix(mix(c2.rgb, c3.rgb, 0.45), c0.rgb * 1.5, 0.26 + 0.20 * z);
        hc = mix(hc, c3.rgb, 0.45 * exp(-d * 3.4) * (1.0 - 0.2 * z));
        hc = mix(hc, mix(c2.rgb, c3.rgb, 0.7), 0.30 * smoothstep(0.0, -0.06, q.y - h));
        col = mix(col, hc, fill(q.y - h));
    }
    // grass, far rows to near ones: light shines through the tips
    for (int i = 0; i < 9; i++) {
        float z = float(i) / 8.0;
        float base = -0.205 - 0.27 * z * z - 0.06 * z + 0.012 * sin(q.x * 3.0 + z * 9.0);
        float H = 0.045 + 0.20 * z * z + 0.05 * z;
        float cell = 0.0065 + 0.0135 * z;
        float ly = q.y - base;
        if (ly > H * 1.25) continue;
        float glow = exp(-abs(q.x + 0.26) * 1.5);
        vec3 lo = mix(vec3(0.17, 0.17, 0.09), c0.rgb * 0.55, 0.25 + 0.75 * z);
        if (ly < 0.0) { col = lo; }
        vec3 hi = mix(vec3(0.40, 0.42, 0.17), c3.rgb, 0.22 + 0.62 * glow) * (0.85 - 0.28 * z);
        float ci = floor(q.x / cell);
        for (int k = -3; k <= 3; k++) {
            float id = ci + float(k);
            vec2 h = hash2(vec2(id, 40.0 + float(i)));
            float bh = H * (0.45 + 0.75 * h.x);
            float v = clamp(ly / bh, 0.0, 1.0);
            if (ly > bh) continue;
            float wind = 0.32 * sin(T * 0.9 - id * cell * 5.0 + z * 2.0) + 0.16 * sin(T * 1.7 + h.y * 6.0) + (h.y - 0.5) * 1.1 + 0.18;
            float cx = (id + 0.5 + (h.y - 0.5) * 0.9) * cell + wind * v * v * bh * 0.42;
            float wd = cell * (0.30 + 0.12 * h.x) * (1.0 - v * 0.92);
            float a = smoothstep(wd + AA, wd - AA, abs(q.x - cx));
            vec3 bc = mix(lo, hi, v * v * (0.5 + 0.5 * h.x));
            // ears and a few poppies
            col = mix(col, bc, a);
            if (h.x > 0.86 && i > 2) {
                float r = 0.0028 + 0.0065 * z;
                vec2 tp = vec2(q.x - ((id + 0.5 + (h.y - 0.5) * 0.9) * cell + wind * bh * 0.42 * 0.9), ly - bh * 0.95);
                float fl = length(tp * vec2(1.0, 1.35)) - r * (0.85 + 0.15 * sin(atan(tp.y, tp.x) * 4.0 + h.y * 9.0));
                vec3 fc = mix(vec3(0.62, 0.10, 0.08), vec3(1.0, 0.38, 0.20), clamp(0.5 + tp.y / r * 0.5, 0.0, 1.0)) * (0.55 + 0.6 * glow);
                col = mix(col, fc, fill(fl));
            }
        }
    }
    // seeds in the light
    for (int i = 0; i < 14; i++) {
        vec2 h = hash2(vec2(float(i), 70.0));
        vec2 p = vec2(fract(h.x + T * 0.007 * (0.6 + h.y)) * ASP * 1.1 - ASP * 0.55, -0.24 + 0.34 * h.y + 0.02 * sin(T * 0.5 + h.x * 20.0));
        float r = length(q - p);
        col += c3.rgb * 0.55 * exp(-r * r / 0.0000060) * (0.5 + 0.5 * sin(T * 0.6 + h.x * 30.0));
    }
    return col;
}

// ---------------------------------------------------------------- 5: forest in the mist
vec3 sMist(vec2 q, float T) {
    vec2 s = q - vec2(0.27, 0.285);
    float d = length(s);
    vec3 col = mix(c3.rgb, c2.rgb, smoothstep(-0.05, 0.55, q.y + 0.12 * q.x));
    col += c3.rgb * (0.38 * exp(-d * 4.5) + 0.16 * exp(-d * 1.8));
    col = min(col, vec3(1.0, 0.90, 0.78));
    col = mix(col, vec3(1.22, 1.17, 1.06), smoothstep(0.040, 0.036, d));
    float far = 0.02 + peaks(q.x, 5.0, 1.0, 0.24) - 0.02;
    col = mix(col, mix(c3.rgb, c2.rgb, 0.66), fill(q.y - far) * 0.65 * smoothstep(-0.10, 0.16, q.y));
    for (int i = 0; i < 7; i++) {
        float z = float(i) / 6.0;
        float g = 0.07 - 0.50 * z + (0.17 - 0.05 * z) * (noise(vec2(q.x * (1.1 + 0.5 * z) + float(i) * 5.7, 3.0)) - 0.5);
        g += 0.10 * z * smoothstep(0.1, 0.9, abs(q.x));
        float H = 0.055 + 0.24 * z * z + 0.05 * z;
        float dr = min(q.y - g - H * 0.075, min(spruceRow(q, g, H * 0.30, H, float(i) * 3.0), spruceRow(q + vec2(H * 0.13, 0.0), g - H * 0.07, H * 0.36, H * 0.95, float(i) * 3.0 + 1.5)));
        vec3 tc = mix(mix(c2.rgb, c3.rgb, 0.42), c0.rgb, pow(0.16 + 0.84 * z, 0.75));
        tc += c3.rgb * 0.16 * exp(-d * 2.6) * (1.0 - z);
        // mist gathers at the foot of each row and drifts
        float fog = smoothstep(g + H * 0.75, g - H * 0.55, q.y);
        float dr2 = fbm3(vec2(q.x * 2.3 - T * (0.010 + 0.012 * z) + float(i) * 3.0, q.y * 6.0 + float(i)));
        vec3 mc = mix(mix(c2.rgb, c3.rgb, 0.60), c1.rgb, z * 0.95);
        tc = mix(tc, mc, fog * (0.35 + 0.75 * dr2) * (1.0 - 0.45 * z));
        col = mix(col, tc, fill(dr));
        float veil = smoothstep(0.42, 0.80, dr2) * gauss(q.y - g - H * 0.25, H * 0.55 + 0.02);
        col = mix(col, mc, veil * 0.38 * (1.0 - 0.7 * z));
    }
    // birds crossing
    for (int i = 0; i < 6; i++) {
        vec2 h = hash2(vec2(float(i), 6.0));
        vec2 p = q - vec2(mod(T * 0.012 + 0.55, ASP + 0.6) - ASP * 0.5 - 0.3 + h.x * 0.17, 0.30 + h.y * 0.07 + 0.01 * sin(T * 0.3 + h.x * 9.0));
        float f = 0.55 * sin(T * 3.2 + h.x * 20.0) + 0.2, w = 0.0075;
        float b = abs(p.y - abs(p.x) * f + p.x * p.x * 40.0) - 0.0009;
        col = mix(col, c0.rgb * 1.3, smoothstep(AA, -AA, b) * step(abs(p.x), w) * 0.8);
    }
    return col;
}

// ---------------------------------------------------------------- 6: rain on a window
vec3 cityBokeh(vec2 q, float T, float sharp) {
    vec3 col = mix(c1.rgb * 0.85, c0.rgb, smoothstep(-0.25, 0.5, q.y));
    col += c2.rgb * 0.16 * exp(-abs(q.y + 0.12) * 5.0) * (0.6 + 0.8 * noise(vec2(q.x * 1.8, 2.0)));
    for (int l = 0; l < 3; l++) {
        float z = float(l), sc = 5.0 + 3.2 * z;
        vec2 p = q * sc + vec2(z * 7.7, z * 3.1);
        vec2 id = floor(p);
        for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
            vec2 c = id + vec2(float(x), float(y));
            float h = hash(c + z * 17.0);
            vec2 pos = (c + 0.5 + (hash2(c + 5.0) - 0.5) * 0.9 - vec2(z * 7.7, z * 3.1)) / sc;
            float where = gauss(pos.y + 0.13, 0.20);
            if (h > 0.18 + 0.62 * where) continue;
            float r = (0.62 - 0.10 * z) / sc * (0.65 + 0.45 * hash(c + 9.0));
            float d = length(q - pos);
            float disc = smoothstep(r, r * mix(0.55, 0.90, sharp), d) * (0.70 + 0.30 * smoothstep(r * 0.5, r, d));
            float k = hash(c + 21.0);
            vec3 tint = k < 0.52 ? c2.rgb : k < 0.80 ? c3.rgb : k < 0.92 ? vec3(0.95, 0.24, 0.18) : vec3(1.0, 0.92, 0.80);
            float tw = 0.85 + 0.15 * sin(T * 0.4 + h * 60.0);
            col += tint * disc * (0.12 + 0.58 * where) * tw * (0.55 + 0.45 * hash(c + 2.0));
        }
    }
    return col;
}
// a drop: xy = the offset inside it, z = coverage
vec3 dropAt(vec2 v, float r) { float d = length(v) / r; return vec3(v / r, smoothstep(1.0, 0.86, d)); }
vec3 sRain(vec2 q, float T) {
    vec3 dr = vec3(0.0);
    float trail = 0.0;
    // small ones that stay, fade out and come back elsewhere
    for (int l = 0; l < 3; l++) {
        float sc = 11.0 + 13.0 * float(l);
        vec2 p = q * sc + float(l) * 9.3, id = floor(p);
        float h = hash(id + float(l));
        float ph = T * 0.035 + h * 9.0, k = floor(ph), life = fract(ph);
        vec2 o = (hash2(id + k * 3.0) - 0.5) * 0.62;
        float r = (0.05 + 0.15 * pow(hash(id + k), 2.0)) * smoothstep(0.0, 0.05, life) * smoothstep(1.0, 0.75, life);
        if (hash(id + k * 7.0) < 0.42 && r > 0.02) {
            vec3 d = dropAt((fract(p) - 0.5 - o) * vec2(1.0, 0.88 + 0.1 * h), r);
            if (d.z > dr.z) dr = d;
        }
    }
    // the ones that run: a column each, they stop and go, wiping the mist and leaving beads
    for (int l = 0; l < 2; l++) {
        float cw = 0.150 - 0.052 * float(l), off = 0.031 * float(l);
        float ci = floor((q.x + off) / cw);
        float h = hash(vec2(ci, 50.0 + float(l)));
        float cx = (ci + 0.5 + (h - 0.5) * 0.45) * cw - off;
        cx += 0.007 * sin(q.y * 15.0 + h * 40.0) + 0.004 * sin(q.y * 37.0 + h * 90.0);
        float per = 1.5 + 0.8 * hash(vec2(ci, 3.0));
        float tt = T * (0.055 + 0.055 * h) + h * 30.0;
        float s = tt + 0.055 * sin(tt * 9.0 + h * 9.0);
        float head = 0.62 - mod(s, per);
        float r = 0.0085 + 0.0060 * hash(vec2(ci, 8.0 + floor(s / per)));
        vec2 v = vec2(q.x - cx, q.y - head);
        v.y *= v.y > 0.0 ? 0.62 : 0.95;
        vec3 d = dropAt(v, r);
        if (d.z > dr.z) dr = d;
        float above = q.y - head;
        if (above > 0.0) {
            float tr = smoothstep(r * 0.75, r * 0.45, abs(q.x - cx)) * exp(-above * 3.2);
            trail = max(trail, tr);
            float by = floor(q.y * 46.0), bh = hash(vec2(by, ci + 7.0));
            if (bh < 0.38) {
                vec3 b = dropAt(vec2(q.x - cx - (bh - 0.28) * 0.012, (fract(q.y * 46.0) - 0.5) / 46.0), r * 0.38 * exp(-above * 1.6) + 0.0006);
                b.z *= exp(-above * 2.0);
                if (b.z > dr.z) dr = b;
            }
        }
    }
    float clear = max(dr.z, trail);
    // a drop is a lens: the street upside down in it
    vec2 g = mix(q, vec2(q.x, -0.10) - dr.xy * vec2(0.30, 0.30), dr.z);
    vec3 col = cityBokeh(g, T, dr.z);
    vec3 mist = mix(c1.rgb, c3.rgb, 0.10) * 0.42;
    col = mix(mix(col, mist, 0.26 + 0.10 * fbm3(q * 3.0)), col * 1.12, clear);
    float edge = dr.z * smoothstep(0.55, 1.0, length(dr.xy));
    col *= 1.0 - 0.50 * edge * smoothstep(-0.3, 0.8, dr.y);
    col += (c3.rgb * 0.5 + 0.35) * dr.z * exp(-dot(dr.xy - vec2(-0.32, 0.42), dr.xy - vec2(-0.32, 0.42)) * 16.0) * 0.55;
    col += c2.rgb * 0.22 * edge * smoothstep(0.0, -0.9, dr.y);
    return col;
}

// ---------------------------------------------------------------- 7: cabin in the snow
vec3 sSnow(vec2 q, float T) {
    vec2 mo = q - vec2(-0.43, 0.29);
    float md = length(mo);
    vec3 col = mix(c1.rgb * 1.15, c0.rgb, smoothstep(-0.08, 0.5, q.y));
    col += starField(q, T) * smoothstep(0.05, 0.35, q.y) * 0.75;
    col += c3.rgb * (0.25 * exp(-md * 7.0) + 0.09 * exp(-md * 2.2));
    float maria = fbm3(mo * 34.0 + 5.0);
    col = mix(col, vec3(0.93, 0.95, 1.0) * (0.72 + 0.32 * maria), smoothstep(0.042, 0.042 - AA * 2.0, md));
    // mountains with snow on the lit side
    for (int i = 0; i < 2; i++) {
        float z = float(i);
        float h = -0.03 - 0.045 * z + peaks(q.x, 14.0 + 3.0 * z, 1.3 + 0.5 * z, 0.25 - 0.08 * z);
        float hd = peaks(q.x + 0.012, 14.0 + 3.0 * z, 1.3 + 0.5 * z, 0.25 - 0.08 * z) - 0.03 - 0.045 * z;
        float lit = clamp(0.5 + (h - hd) * -26.0, 0.0, 1.0);
        float sn = smoothstep(0.25, 0.75, fbm(vec2(q.x * 9.0 + (q.y - h) * 5.0, (q.y - h) * 16.0 + z)) + 0.20 + (q.y - h) * 1.2);
        vec3 m = mix(c1.rgb * 0.85, mix(c2.rgb, c3.rgb, 0.30 + 0.40 * lit), sn * 0.78);
        m = mix(m, c1.rgb * 1.2, smoothstep(h - 0.02, h - 0.24, q.y) * 0.85);
        col = mix(col, m, fill(q.y - h));
    }
    // two rows of forest, snow resting on the branches
    for (int i = 0; i < 3; i++) {
        float z = float(i);
        float g = -0.125 - 0.040 * z + 0.030 * noise(vec2(q.x * 2.2 + z * 4.0, 2.0));
        float H = 0.085 + 0.055 * z;
        float side = i == 2 ? smoothstep(0.16, 0.46, abs(q.x - 0.20)) : 1.0;
        float d = spruceRow(q, g, H * 0.40, H * side, 21.0 + z);
        float up = spruceRow(q + vec2(-0.0015, 0.006 + 0.002 * z), g, H * 0.40, H * side, 21.0 + z);
        vec3 tc = mix(c1.rgb * 0.75, c0.rgb * 0.9, 0.35 + 0.28 * z);
        tc = mix(tc, mix(c2.rgb, c3.rgb, 0.55), smoothstep(-0.002, 0.004, up) * (0.62 - 0.08 * z));
        col = mix(col, tc, fill(min(d, q.y - g)));
    }
    // snow fields
    vec2 cab = vec2(0.20, -0.225);
    float ground = -0.205 + 0.030 * sin(q.x * 2.1 + 0.6) + 0.010 * noise(vec2(q.x * 6.0, 9.0));
    if (q.y < ground) {
        float dep = ground - q.y;
        vec3 sn = mix(mix(c2.rgb, c3.rgb, 0.62), mix(c1.rgb, c2.rgb, 0.75), smoothstep(0.0, 0.32, dep));
        sn *= 0.80 + 0.25 * fbm3(vec2(q.x * 2.4, dep * 11.0));
        sn += c3.rgb * 0.10 * smoothstep(0.62, 0.85, noise(vec2(q.x * 3.0 + dep * 5.0, dep * 7.0)));
        // the windows' light on the snow, a trodden path to the door
        vec2 gl = (q - cab - vec2(0.0, -0.045)) * vec2(1.0, 2.6);
        sn += vec3(1.0, 0.56, 0.20) * 0.46 * exp(-dot(gl, gl) * 42.0);
        float px = cab.x + 0.012 + 0.16 * sin(dep * 9.0) * smoothstep(0.0, 0.3, dep) - dep * 0.25;
        sn *= 1.0 - 0.24 * smoothstep(0.012 + dep * 0.10, 0.006 + dep * 0.05, abs(q.x - px)) * smoothstep(0.015, 0.05, dep);
        float sp = hash(floor(q / 0.0022));
        sn += step(0.9965, sp) * 0.30 * (0.5 + 0.5 * sin(T * 1.3 + sp * 9000.0));
        col = sn;
    }
    // the cabin
    vec2 p = q - cab;
    vec3 warm = vec3(1.0, 0.66, 0.28);
    // smoke first, behind the roof
    vec2 sm = p - vec2(0.046, 0.115);
    if (sm.y > 0.0 && sm.y < 0.34) {
        float w = 0.007 + sm.y * 0.13;
        float cx = 0.05 * sm.y + 0.10 * sm.y * sm.y + 0.012 * sin(sm.y * 22.0 - T * 0.55);
        float a = gauss(sm.x - cx, w) * (0.25 + 0.95 * fbm3(vec2(sm.x * 15.0, sm.y * 11.0 - T * 0.22)));
        col = mix(col, mix(c2.rgb, c3.rgb, 0.65), a * 0.52 * smoothstep(0.34, 0.03, sm.y) * smoothstep(0.0, 0.015, sm.y));
    }
    col = mix(col, c0.rgb * 1.5, fill(box(p - vec2(0.046, 0.085), vec2(0.0085, 0.030))));
    col = mix(col, c3.rgb * 0.95, fill(box(p - vec2(0.046, 0.1165), vec2(0.0105, 0.0035))));
    float wall = box(p - vec2(0.0, 0.020), vec2(0.075, 0.034));
    vec3 wood = mix(vec3(0.17, 0.095, 0.060), vec3(0.075, 0.045, 0.040), smoothstep(0.25, 0.9, fract((p.y + 0.02) / 0.0085)));
    col = mix(col, wood, fill(wall));
    float roof = max(abs(p.x) * 0.56 + p.y - 0.108, 0.048 - p.y);
    col = mix(col, mix(c2.rgb, c3.rgb, 0.80 + 0.2 * smoothstep(0.05, 0.10, p.y)) * (p.x > 0.0 ? 0.78 : 1.0), fill(roof));
    col = mix(col, c0.rgb * 1.2, fill(box(p - vec2(0.0, 0.0485), vec2(0.104, 0.0018))) * 0.75);
    for (int i = 0; i < 2; i++) {
        vec2 w = p - vec2(i == 0 ? -0.042 : 0.048, 0.022);
        float wd = box(w, vec2(0.0135, 0.0125));
        float cross_ = min(abs(w.x), abs(w.y)) - 0.0010;
        col = mix(col, mix(warm, vec3(1.0, 0.86, 0.55), exp(-dot(w, w) * 9000.0)) * (0.96 + 0.04 * sin(T * 2.1)), fill(wd));
        col = mix(col, vec3(0.10, 0.055, 0.035), fill(max(wd, cross_)));
        col += warm * 0.20 * exp(-max(wd, 0.0) * 42.0);
    }
    col = mix(col, vec3(0.095, 0.052, 0.036), fill(box(p - vec2(0.004, 0.0105), vec2(0.0105, 0.0235))));
    col = mix(col, warm * 0.85, fill(box(p - vec2(0.004, 0.0235), vec2(0.0045, 0.0045))));
    return snowFall(col, q, T, mix(c3.rgb, vec3(1.0), 0.45), 1.0);
}

// ---------------------------------------------------------------- 8: fireflies in the forest
vec3 sFireflies(vec2 q, float T) {
    vec2 g = (q - vec2(0.10, 0.06)) * vec2(0.85, 1.05);
    float lit = exp(-dot(g, g) * 5.5);
    vec3 col = mix(c0.rgb, c1.rgb, 0.55 + 0.45 * lit) + mix(c2.rgb, vec3(0.62, 0.80, 0.62), 0.45 * lit) * lit * 0.62;
    col += c2.rgb * 0.10 * fbm3(q * 3.0 + T * 0.02);
    for (int i = 0; i < 6; i++) {
        float z = float(i) / 5.0;
        float cell = 0.085 + 0.17 * z;
        float gy = -0.17 - 0.20 * z + 0.03 * noise(vec2(q.x * 3.0, float(i)));
        vec3 tc = mix(mix(c1.rgb, c2.rgb, 0.52 * lit + 0.12), c0.rgb * 0.55, pow(0.15 + 0.85 * z, 0.8));
        float c = floor(q.x / cell), tr = 1.0;
        for (int k = -1; k <= 1; k++) {
            float id = c + float(k);
            vec2 h = hash2(vec2(id, 30.0 + float(i)));
            if (h.x < 0.22) continue;
            // the clearing stays open in the near rows
            float cx = (id + 0.5 + (h.y - 0.5) * 0.8) * cell;
            if (i > 2 && abs(cx - 0.08) < 0.22 + 0.10 * z) continue;
            float yy = q.y - gy;
            float w = (0.0055 + 0.026 * z * z + 0.006 * z) * (0.75 + 0.5 * h.x);
            w *= 1.0 + 0.9 * exp(-max(yy, 0.0) * (26.0 - 14.0 * z)) - 0.35 * clamp(yy, 0.0, 0.8);
            float bend = (h.y - 0.5) * 0.10 * yy + 0.006 * sin(yy * 9.0 + h.x * 20.0);
            float dd = abs(q.x - cx - bend) - w * (0.94 + 0.12 * noise(vec2(q.y * 40.0, id)));
            tr = min(tr, dd);
            // branches high up
            float by = yy - (0.36 + 0.22 * h.y);
            float side = h.x > 0.6 ? 1.0 : -1.0;
            float bx = (q.x - cx - bend) * side;
            if (bx > 0.0 && bx < 0.18) tr = min(tr, abs(by - bx * 0.75 - 0.02 * sin(bx * 40.0)) - w * 0.22 * (1.0 - bx / 0.18));
        }
        float gr = q.y - gy - 0.008 * (1.0 + 2.0 * z) * noise(vec2(q.x * (140.0 - 60.0 * z), float(i)));
        col = mix(col, tc, fill(min(tr, gr)));
        // mist between the rows
        float m = gauss(q.y - gy - 0.02, 0.085) * (0.35 + 0.65 * fbm3(vec2(q.x * 3.0 - T * 0.014 * (1.0 + z), q.y * 7.0 + float(i) * 3.0)));
        col = mix(col, mix(c1.rgb, c2.rgb, 0.85 * lit + 0.15), m * 0.52 * (1.0 - z));
        // canopy closes the top
        if (q.y < 0.02) continue;
        vec2 lp = q * (9.0 - 3.0 * z) + vec2(float(i) * 6.0 + 0.05 * sin(T * 0.3 + q.x * 3.0 + z * 5.0), float(i));
        float leaves = fbm(lp) + 0.42 * (noise(q * (95.0 - 40.0 * z) + float(i) * 9.0) - 0.5);
        float can = (q.y - 0.36 + 0.05 * z) * 1.9 + 0.30 * smoothstep(0.35, 0.95, abs(q.x - 0.08)) * z;
        col = mix(col, tc, smoothstep(0.50, 0.57, leaves + can) * 0.94);
    }
    // ferns in front
    for (int k = -2; k <= 2; k++) {
        float cell = 0.055, id = floor(q.x / cell) + float(k);
        vec2 h = hash2(vec2(id, 77.0));
        float edge = smoothstep(0.15, 0.85, abs(q.x));
        for (int j = 0; j < 3; j++) {
            float a = (h.x - 0.5) * 1.7 + (float(j) - 1.0) * 0.75, H = (0.055 + 0.075 * h.y) * (0.7 + 1.0 * edge);
            vec2 p = q - vec2((id + 0.5) * cell, -0.49 + 0.03 * edge);
            float v = p.y / H;
            if (v < 0.0 || v > 1.0) continue;
            float cx = a * H * v * v + 0.004 * sin(T * 0.6 + h.x * 9.0) * v;
            float leaf = 0.0165 * sin(v * 2.9) * (0.55 + 0.45 * abs(sin(v * 46.0)));
            col = mix(col, mix(c0.rgb * 0.45, c2.rgb * 0.40, v * lit), smoothstep(AA, -AA, abs(p.x - cx) - leaf));
        }
    }
    // the fireflies: slow loops, each breathes its light
    vec3 ff = c3.rgb;
    for (int i = 0; i < 34; i++) {
        float n = float(i);
        vec2 h = hash2(vec2(n, 12.0));
        float z = hash(vec2(n, 14.0));
        vec2 p = vec2((h.x - 0.5) * ASP * 1.05, -0.40 + 0.52 * h.y * (0.5 + 0.5 * hash(vec2(n, 2.0))));
        p += vec2(0.06 * sin(T * 0.13 * (0.6 + z) + n) + 0.02 * sin(T * 0.41 + n * 2.0), 0.035 * sin(T * 0.17 + n * 1.7) + 0.012 * cos(T * 0.53 + n));
        float b = pow(0.5 + 0.5 * sin(T * (0.45 + 0.5 * z) + n * 2.4), 2.0) * 0.9 + 0.1;
        vec2 v = q - p;
        float d2 = dot(v, v), r = 0.0011 + 0.0021 * z * z;
        col += ff * b * (1.15 * exp(-d2 / (r * r)) + 0.34 * exp(-d2 / (r * r * 34.0)) + 0.055 * exp(-d2 / (r * r * 520.0)));
        col += mix(ff, vec3(1.0), 0.6) * b * exp(-d2 / (r * r * 0.35)) * 0.6;
    }
    return col;
}

// ---------------------------------------------------------------- 9: Earth from orbit
float hash3(vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
float noise3(vec3 p) {
    vec3 i = floor(p), f = fract(p);
    vec3 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(hash3(i), hash3(i + vec3(1, 0, 0)), u.x), mix(hash3(i + vec3(0, 1, 0)), hash3(i + vec3(1, 1, 0)), u.x), u.y),
               mix(mix(hash3(i + vec3(0, 0, 1)), hash3(i + vec3(1, 0, 1)), u.x), mix(hash3(i + vec3(0, 1, 1)), hash3(i + vec3(1, 1, 1)), u.x), u.y), u.z);
}
float fbmS(vec3 p, int n) {
    float v = 0.0, a = 0.5;
    for (int i = 0; i < 9; i++) { if (i >= n) break; v += a * noise3(p); p = p.yzx * 2.03 + 1.7; a *= 0.5; }
    return v;
}
// height of the ground: sea below 0.5, coasts broken by a warp
float earthLand(vec3 g, vec3 w, int n) { return fbmS(g * 2.3 + 4.0 + w * 0.42, n) + 0.018; }
// clouds: weather systems with fine structure; cyclones wind the field up around their eyes
vec3 cyclone(vec3 g, vec3 k, float w) {
    float d = 1.0 - dot(g, k);
    float a = w * exp(-d * 150.0);
    return g * cos(a) + cross(k, g) * sin(a) + k * dot(k, g) * (1.0 - cos(a));
}
float earthCloud(vec3 g, float T, int n) {
    vec3 p = cyclone(g, normalize(vec3(-0.25, 0.42, 0.87)), 4.2);
    p = cyclone(p, normalize(vec3(0.80, 0.50, 0.35)), 4.4);
    p = cyclone(p, normalize(vec3(-0.90, 0.40, -0.20)), 4.8);
    p = cyclone(p, normalize(vec3(0.15, 0.55, -0.82)), 5.2);
    p = p * 2.7 + vec3(T * 0.0016, 0.0, 0.0);
    float sys = fbmS(p * vec3(1.0, 1.8, 1.0), 3);
    vec3 w = vec3(noise3(p * 2.1 + 3.0), noise3(p * 2.1 + 11.0), noise3(p * 2.1 + 19.0)) - 0.5;
    float fine = fbmS(p * vec3(2.8, 3.8, 2.8) + w * 1.9 + sys * 2.0, n);
    // bands of systems, cells of fair-weather cumulus between them
    return smoothstep(0.50, 0.86, sys * 0.80 + fine * 0.62 - 0.065) + 0.30 * smoothstep(0.56, 0.74, fine) * smoothstep(0.36, 0.50, sys);
}
vec3 sEarth(vec2 q, float T) {
    vec2 c = vec2(-0.10, -1.02);
    float R = 1.12;
    vec2 v = q - c;
    float r = length(v), AR = AA * 1.2;
    vec3 L = normalize(vec3(0.74, 0.42, -0.30));
    vec3 col = c0.rgb;
    if (r > R - AR) {
        // the band of the Milky Way behind
        vec2 m = rot(q - vec2(-0.25, 0.34), -0.42);
        float dust = fbm(m * vec2(3.0, 6.0) + 5.0);
        col += mix(vec3(0.10, 0.12, 0.22), vec3(0.24, 0.19, 0.20), dust) * gauss(m.y + 0.06 * (dust - 0.5), 0.13) * smoothstep(0.28, 0.80, fbm(m * vec2(5.0, 9.0))) * 0.75;
        col += starField(q, T) * 0.95;
    }
    vec3 air = c2.rgb;
    vec2 u = v / r;
    float day = smoothstep(-0.42, 0.62, dot(u, normalize(L.xy)));
    if (r < R + AR) {
        vec3 n = vec3(v, sqrt(max(R * R - r * r, 0.0))) / R;
        float ca = cos(T * 0.0045 + 4.68), sa = sin(T * 0.0045 + 4.68);
        // the globe's own axes, and the light in them
        vec3 g = vec3(n.x, n.y * 0.80 - n.z * 0.60, n.y * 0.60 + n.z * 0.80);
        g = vec3(ca * g.x + sa * g.z, g.y, -sa * g.x + ca * g.z);
        vec3 l = vec3(L.x, L.y * 0.80 - L.z * 0.60, L.y * 0.60 + L.z * 0.80);
        l = vec3(ca * l.x + sa * l.z, l.y, -sa * l.x + ca * l.z);
        float ndl = dot(n, L);
        vec3 lt = normalize(l - g * ndl);                      // towards the sun along the ground
        float lit = smoothstep(-0.10, 0.50, ndl), graz = 1.0 - smoothstep(0.0, 0.75, ndl);

        vec3 w = vec3(noise3(g * 6.0), noise3(g * 6.0 + 9.0), noise3(g * 6.0 + 17.0)) - 0.5;
        float land = earthLand(g, w, 9), isl = smoothstep(0.500, 0.504, land);
        vec3 s;
        // deep water, shelves and shoals
        vec3 sea = mix(c1.rgb * 0.30, c1.rgb * 0.72, smoothstep(0.36, 0.48, land));
        sea = mix(sea, vec3(0.06, 0.38, 0.46), smoothstep(0.474, 0.501, land) * 0.75);
        vec3 h = normalize(L + vec3(0.0, 0.0, 1.0));
        float gl = max(dot(n, h), 0.0);
        sea += vec3(1.0, 0.84, 0.62) * (0.42 * pow(gl, 90.0) + 0.16 * pow(gl, 14.0)) * (0.75 + 0.5 * noise3(g * 60.0));
        s = sea;
        // (at night the ground is black: only the towns show)
        if (isl > 0.0 && lit > 0.0) {
            float veg = fbmS(g * 6.0 + 9.0, 5), dry = smoothstep(0.55, 0.10, abs(abs(g.y) - 0.38) * 2.4);
            float hgt = land + 0.05 * fbmS(g * 34.0, 4);
            // relief: the slope towards the sun
            float up = earthLand(g + lt * 0.0045, w, 9) + 0.05 * fbmS((g + lt * 0.0045) * 34.0, 4);
            float rel = clamp(1.0 - (up - hgt) * 34.0, 0.35, 1.75);
            vec3 gr = mix(vec3(0.045, 0.115, 0.040), vec3(0.16, 0.22, 0.085), smoothstep(0.36, 0.60, veg));
            gr = mix(gr, mix(vec3(0.42, 0.29, 0.16), vec3(0.62, 0.48, 0.30), veg), smoothstep(0.42, 0.62, veg * 0.6 + dry * 0.42));
            gr = mix(gr, vec3(0.30, 0.25, 0.21), smoothstep(0.575, 0.625, hgt));
            gr = mix(gr, vec3(0.86, 0.90, 0.95), smoothstep(0.655, 0.680, hgt + max(abs(g.y) - 0.55, 0.0) * 0.35));
            s = mix(sea, gr * rel, isl);
        }
        // clouds over their own shadows, lit from the sun's side
        float cl = min(earthCloud(g, T, 7), 1.0);
        float cs = min(earthCloud(g + lt * 0.010, T, 5), 1.0);
        s *= 1.0 - 0.55 * cs * (1.0 - cl);
        float thick = clamp(0.80 + (cl - cs) * 1.5, 0.42, 1.18);
        vec3 cc = mix(vec3(0.46, 0.55, 0.70), vec3(1.0, 0.985, 0.96), clamp(thick, 0.0, 1.0)) * (0.80 + 0.22 * thick);
        cc = mix(cc, cc * vec3(1.12, 0.74, 0.52), graz * 0.75 * smoothstep(-0.12, 0.10, ndl));
        vec3 e = mix(s, cc, smoothstep(0.02, 0.85, cl) * 0.94) * (0.012 + 1.10 * lit);
        // the night side: towns, the roads between them, moonlit cloud
        float nt = smoothstep(0.08, -0.12, ndl);
        if (nt > 0.0) {
            float pop = smoothstep(0.36, 0.60, fbmS(g * 7.0 + 2.0, 3) + 0.10 * smoothstep(0.56, 0.505, land)) * isl;
            float core = pow(noise3(g * 46.0 + 3.0), 5.0) * 3.2;
            float dots = smoothstep(0.58, 0.92, noise3(g * 210.0)) * (0.35 + core) + 0.55 * smoothstep(0.62, 0.95, noise3(g * 420.0));
            float road = pow(1.0 - abs(noise3(g * 26.0 + w * 2.0) * 2.0 - 1.0), 26.0) * smoothstep(0.35, 0.75, noise3(g * 300.0));
            vec3 tw = mix(vec3(1.0, 0.56, 0.20), vec3(1.0, 0.86, 0.62), clamp(core, 0.0, 1.0));
            e += tw * pop * (dots * (0.45 + 0.9 * core) + road * 0.55 + core * 0.16) * nt * (1.0 - 0.85 * cl);
            e += (c1.rgb * 0.045 + vec3(0.10, 0.13, 0.20) * cl * (0.35 + 0.4 * thick)) * nt;
            // a storm far off: slow, soft glimmers inside the cloud
            vec3 st = floor(g * 9.0);
            float fl = pow(max(sin(T * (0.35 + 0.3 * hash3(st)) + hash3(st + 5.0) * 40.0), 0.0), 60.0);
            vec3 sf = fract(g * 9.0) - 0.5;
            e += vec3(0.62, 0.70, 1.0) * fl * step(0.72, hash3(st + 2.0)) * exp(-dot(sf, sf) * 26.0) * cl * cl * nt * 0.55;
        }
        e += vec3(1.0, 0.40, 0.14) * 0.055 * gauss(ndl - 0.02, 0.07) * (0.3 + cl);
        // air: thin overhead, thick towards the edge
        float fr = pow(1.0 - n.z, 2.6);
        vec3 ac = mix(air, vec3(0.80, 0.92, 1.0), 0.45 * fr) * (0.02 + 1.12 * lit);
        ac = mix(ac, vec3(1.0, 0.52, 0.26) * 0.75, 0.55 * gauss(ndl - 0.03, 0.11));
        e = mix(e, ac, clamp(fr * 1.02 + 0.07, 0.0, 0.93) * (0.12 + 0.88 * smoothstep(-0.22, 0.25, ndl)));
        col = mix(col, e, smoothstep(AR, -AR, r - R));
    }
    float o = max(r - R, 0.0), out_ = smoothstep(-AR, AR, r - R);
    float rim = out_ * (0.95 * exp(-o * 120.0) + 0.30 * exp(-o * 36.0) + 0.06 * exp(-o * 9.0));
    vec3 rc = mix(air, vec3(0.86, 0.95, 1.0), 0.55 * exp(-o * 190.0));
    rc = mix(rc, vec3(1.0, 0.50, 0.24), 0.65 * gauss(dot(u, normalize(L.xy)) + 0.16, 0.13) * exp(-o * 60.0));
    col += rc * rim * (0.03 + 0.97 * day);
    // airglow over the night edge
    col += vec3(0.30, 0.85, 0.46) * out_ * 0.17 * gauss(o - 0.013, 0.0042) * (1.0 - day) + vec3(0.8, 0.30, 0.30) * out_ * 0.05 * gauss(o - 0.026, 0.009) * (1.0 - day);
    // the sun coming over the edge
    vec2 sp = c + normalize(vec2(0.70, 0.72)) * (R + 0.010);
    vec2 d = q - sp;
    float dl = length(d), an = atan(d.y, d.x);
    float ray = 0.55 + 0.45 * noise(vec2(an * 7.0, 2.0)) * (0.6 + 0.8 * noise(vec2(an * 23.0 + 4.0, 5.0)));
    float above = mix(0.42, 1.0, smoothstep(-0.03, 0.02, r - R));
    col += (c3.rgb * (0.95 * exp(-dl * 15.0) + 0.30 * exp(-dl * 4.2) * ray) + vec3(1.0, 0.98, 0.93) * 3.2 * exp(-dl * dl * 5200.0)) * above;
    float along = r - R;
    col += mix(c3.rgb, vec3(1.0), 0.4) * (0.95 * exp(-abs(along - 0.002) * 230.0) * exp(-dl * 5.5));
    col += c3.rgb * 0.30 * exp(-abs(d.y) * 420.0) * exp(-abs(d.x) * 9.0);
    return 1.0 - exp(-col * 1.45);
}

// ---------------------------------------------------------------- 10: a city by the water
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
vec3 sCity(vec2 q, float T) {
    float hz = -0.17;
    if (q.y > hz + 0.004) return cityAbove(q, T, hz, 1.0);
    if (q.y > hz) {
        // the embankment and its lamps
        float x = fract(q.x * 22.0) - 0.5;
        return c0.rgb * 0.8 + vec3(1.0, 0.72, 0.40) * exp(-x * x * 90.0) * 0.9;
    }
    float dep = hz - q.y;
    float per = 1.0 / (0.05 + dep);
    float w1 = noise(vec2(q.x * 7.0 * (0.4 + per * 0.03), per * 6.0 + T * 0.35)) - 0.5;
    float w2 = noise(vec2(q.x * 26.0, per * 16.0 - T * 0.5)) - 0.5;
    vec3 col = vec3(0.0);
    // the reflection smeared downwards
    for (int i = 0; i < 5; i++) {
        float k = float(i) - 2.0;
        vec2 r = vec2(q.x + (w1 * 0.030 + w2 * 0.014) * (0.25 + dep * 3.0), hz + 0.006 + dep * 0.92 + k * (0.004 + dep * 0.045) + w2 * dep * 0.12);
        col += cityAbove(vec2(r.x, max(r.y, hz + 0.005)), T, hz, 0.0);
    }
    col = col / 5.0 * mix(0.86, 0.42, smoothstep(0.0, 0.33, dep));
    float lamp = fract(q.x * 22.0 + w1 * 0.3) - 0.5;
    col += vec3(1.0, 0.68, 0.36) * exp(-lamp * lamp * 60.0) * 0.34 * exp(-dep * 13.0) * (0.55 + 0.9 * (w2 + 0.5));
    col += mix(c2.rgb, c3.rgb, 0.4) * 0.12 * smoothstep(0.18, 0.42, w2 + w1 * 0.4) * exp(-dep * 4.0);
    return mix(col, c0.rgb, 0.18);
}

// ---------------------------------------------------------------- 11: threads of light
vec3 sThreads(vec2 q, float T, float e) {
    vec3 col = c0.rgb + c1.rgb * 0.13 * exp(-dot(q, q) * 2.2);
    float t = T * 0.16;
    for (int s = 0; s < 3; s++) {
        float S = float(s);
        vec3 a = s == 0 ? c1.rgb : s == 1 ? c2.rgb : c3.rgb;
        vec3 b = s == 0 ? c2.rgb : s == 1 ? c3.rgb : c1.rgb;
        for (int i = 0; i < 20; i++) {
            float k = float(i) / 19.0;
            float x = q.x * (1.55 + 0.25 * S) + S * 2.1;
            // each bundle is a sheet seen from its edge: the threads part and meet
            float y = 0.155 * sin(x * 1.25 + t * (1.0 + 0.2 * S) + k * 1.5)
                    + 0.075 * sin(x * 2.3 - t * 1.3 + k * 2.6 + S)
                    + 0.030 * sin(x * 4.1 + t * 1.9 + k * 4.0);
            y *= (0.80 + 0.45 * e) * (0.72 + 0.28 * S);
            y += (k - 0.5) * 0.20 * sin(x * 0.85 - t * 0.7 + S * 1.9) + (S - 1.0) * 0.045;
            // distance across the thread, not straight up
            float sl = (0.155 * 1.25 * cos(x * 1.25 + t * (1.0 + 0.2 * S) + k * 1.5) + 0.17 * cos(x * 2.3 - t * 1.3 + k * 2.6 + S)) * 1.7;
            float d = abs(q.y - y) / sqrt(1.0 + sl * sl);
            float w = max(AA * 0.75, 0.0009);
            float edge = 0.30 + 0.70 * pow(abs(k * 2.0 - 1.0), 2.0);
            float along = 0.45 + 0.55 * sin(q.x * 2.1 + k * 3.0 - t * 2.4 + S * 2.0);
            float g = exp(-d * d / (w * w)) * 0.55 + 0.00085 / (d + 0.0045) * 0.55;
            col += mix(a, b, k) * g * edge * (0.25 + 0.75 * along) * (0.75 + 0.6 * e);
        }
    }
    return 1.0 - exp(-col * 2.3);
}

// ---------------------------------------------------------------- 12: thunderstorm at sea
vec3 sStorm(vec2 q, float T) {
    float hz = -0.20;
    float k = floor(T / 11.0), t = fract(T / 11.0) * 11.0;
    float bx = (hash(vec2(k, 1.0)) - 0.5) * 1.15;
    // one strike: a quick rise, a slow fade, a weaker second glow
    float fl = smoothstep(0.0, 0.10, t) * exp(-t * 1.9) + 0.35 * smoothstep(0.75, 1.0, t) * exp(-max(t - 0.9, 0.0) * 1.4);
    float y = abs(q.y - hz);
    bool sea = q.y < hz;
    float dep = hz - q.y;
    vec2 p = q;
    if (sea) {
        float per = 1.0 / (0.04 + dep);
        float n = fbm3(vec2(q.x * (2.0 + per * 0.45), per * 3.2 + T * 0.30)) - 0.5;
        p.x += n * (0.02 + dep * 0.35);
        y = max(y + n * (0.02 + dep * 0.65), 0.0);
        p.y = hz + y;
    }
    // the clear strip under the front
    vec3 col = mix(c3.rgb * 0.72, mix(c2.rgb, c3.rgb, 0.22), smoothstep(0.0, 0.10, y));
    col = mix(c1.rgb, col, 0.35 + 0.65 * gauss(p.x - 0.42, 0.52));
    // the cloud deck in perspective, darker bellies, torn lower edge
    float dy = y + 0.10;
    vec2 u = vec2(p.x / (dy + 0.12) * 0.62, 0.50 / (dy + 0.06)) + vec2(T * 0.010, T * 0.004);
    float a = fbm(u * 1.9 + 3.0), b = fbm(u * 1.9 + vec2(0.13, 0.22) + 3.0), f = billow(u * 2.3 + a * 1.4);
    float deck = smoothstep(0.02, 0.17, y + (a - 0.5) * 0.16);
    float shade = clamp(0.40 + (a - b) * 3.4 + (f - 0.62) * 0.95, 0.0, 1.0);
    vec3 cc = mix(c0.rgb * 1.05, mix(c1.rgb, c2.rgb, 0.55), shade);
    cc += c3.rgb * 0.16 * shade * exp(-y * 7.0) * gauss(p.x - 0.42, 0.7);
    vec2 gl = p - vec2(bx, 0.22);
    cc += vec3(0.62, 0.72, 1.0) * fl * exp(-dot(gl, gl) * 7.0) * (0.20 + 1.1 * f * f) * 0.95;
    col = mix(col, cc, deck);
    // rain shafts
    float sh = smoothstep(0.48, 0.80, noise(vec2(p.x * 3.4 + y * 0.9 + T * 0.012, 5.0))) * smoothstep(0.24, 0.04, y);
    sh *= 0.72 + 0.28 * noise(vec2(p.x * 70.0 + y * 22.0, y * 3.0 + T * 1.2));
    col = mix(col, mix(c0.rgb, c1.rgb, 0.80), sh * 0.70);
    // the bolt, from the deck to the horizon, with two side branches
    if (y < 0.30) {
        float s = k * 7.0;
        float path = bx + (noise(vec2(y * 13.0, s)) - 0.5) * 0.11 + (noise(vec2(y * 42.0, s + 3.0)) - 0.5) * 0.032 + (noise(vec2(y * 120.0, s + 5.0)) - 0.5) * 0.010;
        float d = abs(p.x - path);
        float gr = 0.9 * exp(-d * d / (AA * AA * 2.6)) + 0.0011 / (d + 0.0030) * 0.42;
        for (int i = 0; i < 2; i++) {
            float st = 0.20 - 0.075 * float(i), sg = i == 0 ? 1.0 : -1.0;
            float dn = st - y;
            if (dn > 0.0 && dn < 0.11) {
                float bp = path + sg * dn * 0.85 + (noise(vec2(y * 60.0, s + 20.0 + float(i))) - 0.5) * 0.022;
                float bd = abs(p.x - bp);
                gr += (0.45 * exp(-bd * bd / (AA * AA * 1.6)) + 0.00028 / (bd + 0.003)) * (1.0 - dn / 0.11);
            }
        }
        col += vec3(0.80, 0.87, 1.0) * gr * fl * 1.35 * smoothstep(0.30, 0.20, y);
    }
    if (sea) {
        float per = 1.0 / (0.04 + dep);
        float cr = fbm(vec2(q.x * (3.0 + per * 0.8), per * 5.0 + T * 0.45));
        col = col * mix(0.72, 0.34, smoothstep(0.0, 0.3, dep)) + c1.rgb * 0.10;
        col *= 0.62 + 0.80 * cr;
        col += mix(c2.rgb, vec3(0.9), 0.25) * smoothstep(0.60, 0.78, cr) * 0.20;
    }
    // near rain, fine and slanted
    for (int i = 0; i < 2; i++) {
        vec2 r = rot(q, 0.10) * vec2(170.0 - 50.0 * float(i), 9.0 - 2.0 * float(i));
        r.y += T * (6.5 + float(i) * 1.5) + hash(vec2(floor(r.x), 3.0)) * 9.0;
        float h = hash(floor(r) + float(i) * 9.0);
        float s = smoothstep(0.35, 0.0, abs(fract(r.x) - 0.5)) * smoothstep(0.0, 0.5, fract(r.y)) * smoothstep(1.0, 0.7, fract(r.y));
        col += c2.rgb * s * step(h, 0.16) * (0.07 + 0.04 * float(i));
    }
    return col;
}

// ---------------------------------------------------------------- 13: above the clouds (follows the sun)
vec3 sClouds(vec2 q, float T) {
    float hz = -0.03;
    float y = q.y - hz;
    vec2 sp = vec2((sun.x - 0.5) * ASP, min(0.5 - sun.y, 0.36));
    float st = abs(sun.w);
    bool moon = sun.w < 0.0;
    float d = length(q - sp);
    vec3 glow = moon ? vec3(0.78, 0.86, 1.0) : mix(c3.rgb, vec3(1.0, 0.95, 0.85), 0.45);
    vec3 col = mix(c3.rgb * 0.92, c2.rgb, smoothstep(0.0, 0.20, y));
    col = mix(col, c1.rgb, smoothstep(0.08, 0.50, y));
    col = mix(col, mix(c0.rgb, c1.rgb, 0.55), smoothstep(0.32, 0.75, y));
    col += starField(q, T) * opt.x * smoothstep(0.03, 0.25, y);
    // high thin cloud
    float ci = smoothstep(0.45, 0.85, fbm(vec2(q.x * 1.4 + T * 0.004 + q.y, q.y * 7.0 + 4.0)));
    col = mix(col, mix(c2.rgb, c3.rgb, 0.60), ci * 0.28 * smoothstep(0.03, 0.2, y));
    col += glow * st * (0.42 * exp(-d * 7.0) + 0.20 * exp(-d * 2.3));
    if (moon) {
        float ma = fbm3((q - sp) * 38.0 + 5.0);
        col = mix(col, vec3(1.10, 1.13, 1.20) * (0.72 + 0.36 * ma), smoothstep(0.030, 0.030 - AA * 2.0, d) * clamp(st * 1.4, 0.0, 1.0));
    } else col = mix(col, vec3(1.45, 1.38, 1.22), smoothstep(0.034, 0.030, d) * clamp(st * 1.2, 0.0, 1.0));
    // heaps of cloud, far to near: lit crowns, blue folds
    for (int i = 0; i < 8; i++) {
        float z = float(i) / 7.0;
        float f = 6.2 - 4.6 * z;
        float base = hz - 0.012 - 0.44 * pow(z, 1.35);
        float A = 0.045 + 0.17 * z;
        if (q.y > base + A * 1.15) continue;
        float z1 = float(i + 1) / 7.0;
        if (i < 7 && q.y < hz - 0.012 - 0.44 * pow(z1, 1.35) - (0.045 + 0.17 * z1) * 1.05) continue;
        float X = q.x * f + float(i) * 11.3 + T * (0.004 + 0.016 * z);
        float big = noise(vec2(X * 0.55, float(i))) * 1.25 - 0.25;
        vec2 cp = vec2(X, (q.y - base) * f);
        float n = billow(cp * vec2(1.15, 1.35) + vec2(0.0, float(i) * 3.0 - T * 0.006));
        float top = base + A * (big * 0.75 + (n - 0.62) * 1.15);
        float e = 0.10;
        vec2 ld = normalize(vec2(sp.x - q.x, max(sp.y - q.y, 0.25)));
        float n2 = billow((cp + ld * e) * vec2(1.15, 1.35) + vec2(0.0, float(i) * 3.0 - T * 0.006));
        float dt = top - q.y;
        float lit = clamp(0.46 + (n - n2) * 2.4 + 0.42 * exp(-max(dt, 0.0) / (0.30 * A)) - 0.30 * smoothstep(0.0, A * 1.6, dt), 0.0, 1.0);
        float near = exp(-abs(q.x - sp.x) * 1.7) * st;
        vec3 sh = mix(mix(c1.rgb, c2.rgb, 0.55), mix(c0.rgb, c1.rgb, 0.80), z * 0.85);
        vec3 hi = mix(mix(c3.rgb, c2.rgb, 0.30 + 0.25 * z), glow, 0.40 * near);
        vec3 cc = mix(sh, hi, lit);
        cc = mix(cc, mix(c3.rgb, c2.rgb, 0.40), 0.55 * (1.0 - z) * (1.0 - z));
        float soft = 0.003 + 0.010 * z;
        col = mix(col, cc, smoothstep(-soft, soft, dt));
        // the silver lining towards the light
        col += glow * near * 0.26 * exp(-abs(dt - soft) / (0.0035 + 0.004 * z)) * (1.0 - 0.5 * z) * step(-soft * 2.0, dt);
    }
    return col;
}

// ---------------------------------------------------------------- 14: synthwave
vec3 synthSky(vec2 q, float T, float hz) {
    float y = q.y - hz;
    vec3 col = mix(c2.rgb * 0.62, c1.rgb, smoothstep(0.0, 0.24, y));
    col = mix(col, c0.rgb, smoothstep(0.14, 0.60, y));
    col += starField(q, T) * smoothstep(0.10, 0.4, y) * 0.85;
    vec2 s = q - vec2(0.0, hz + 0.165);
    float R = 0.205, d = length(s);
    col += c2.rgb * (0.46 * exp(-max(d - R, 0.0) * 9.0) + 0.10 * exp(-max(d - R, 0.0) * 2.5));
    float v = (s.y + R) / (2.0 * R);
    vec3 sc = mix(c2.rgb * 1.15, c3.rgb * 1.08, smoothstep(0.10, 0.85, v));
    // the gaps widen towards the water
    float b = v * 13.0 - T * 0.10;
    float gap = smoothstep(0.0, 1.0, 1.0 - v / 0.62) * 0.62;
    float w = AA * 13.0 / (2.0 * R) * 1.2;
    float cut = v < 0.62 ? smoothstep(gap - w, gap + w, fract(b)) * smoothstep(1.0, 1.0 - w * 1.5, fract(b)) : 1.0;
    col = mix(col, sc, smoothstep(R, R - AA * 2.0, d) * mix(cut, 1.0, 0.04));
    // two ranges with a neon rim
    for (int i = 0; i < 2; i++) {
        float z = float(i);
        float open = smoothstep(0.10 + 0.06 * z, 0.80, abs(q.x));
        float h = hz + peaks(q.x, 31.0 + z * 5.0, 2.0 + z, 0.24 - 0.09 * z) * open * open * 1.05 + 0.004;
        float dd = q.y - h;
        vec3 m = mix(c0.rgb * 1.2, c1.rgb * 0.95, smoothstep(0.0, 0.16, y) * (1.0 - 0.4 * z));
        float fc = peaks(q.x + dd * 0.8, 41.0 + z, 6.0, 1.0);
        m += c2.rgb * 0.17 * pow(fc, 3.0) * smoothstep(-0.10, 0.0, dd);
        col = mix(col, m, fill(dd));
        vec3 nc = i == 0 ? c2.rgb : mix(c2.rgb, vec3(0.25, 0.85, 1.0), 0.75);
        col += nc * (0.55 * exp(-abs(dd) / (AA * 1.1)) + 0.10 * exp(-abs(dd) * 120.0)) * smoothstep(0.02, 0.3, open);
    }
    return col;
}
vec3 sSynth(vec2 q, float T) {
    float hz = -0.10;
    if (q.y > hz) return synthSky(q, T, hz);
    float dep = hz - q.y;
    // a glossy floor: the sky mirrored under the grid
    vec3 col = synthSky(vec2(q.x, hz + dep * 0.95), T, hz) * 0.26 * exp(-dep * 2.4) + c0.rgb * 0.8;
    float z = 0.13 / dep;
    float gx = q.x * z * 5.6, gz = z * 5.6 * 0.95 + T * 0.45;
    float wx = z * 5.6 * AA, wz = 0.13 * 5.6 * 0.95 / (dep * dep) * AA;
    float dx = abs(fract(gx + 0.5) - 0.5), dz = abs(fract(gz + 0.5) - 0.5);
    // lines at least a pixel wide, fading once closer than that
    float lx = smoothstep(max(0.018, wx * 1.3) + wx, max(0.018, wx * 1.3) - wx, dx) * clamp(0.32 / wx, 0.0, 1.0);
    float lz = smoothstep(max(0.018, wz * 1.3) + wz, max(0.018, wz * 1.3) - wz, dz) * clamp(0.32 / wz, 0.0, 1.0);
    float gl = exp(-dx * 13.0) * clamp(0.5 / wx, 0.0, 1.0) + exp(-dz * 13.0) * clamp(0.5 / wz, 0.0, 1.0);
    vec3 nc = mix(vec3(0.25, 0.80, 1.0), c2.rgb, smoothstep(0.30, 0.02, dep));
    float fade = smoothstep(1.35, 0.25, abs(q.x) * 1.1);
    col += nc * (max(lx, lz) * 0.80 + gl * 0.16) * (0.35 + 0.65 * fade);
    col += mix(c2.rgb, c3.rgb, 0.45) * (0.75 * exp(-dep * 90.0) + 0.24 * exp(-dep * 16.0)) * (0.35 + 0.65 * gauss(q.x, 0.55));
    return col;
}

void main() {
    vec2 uv = qt_TexCoord0;
    ASP = size.x / max(size.y, 1.0);
    vec2 q = vec2((uv.x - 0.5) * ASP, 0.5 - uv.y);
    AA = 1.0 / max(size.y, 1.0);
    float T = time, e = opt.w;
    int m = int(mode + 0.5);
    vec3 col;
    if (m == 0) col = sMilky(q, T);
    else if (m == 1) col = sNebula(q, T);
    else if (m == 2) col = sGalaxy(q, T);
    else if (m == 3) col = sOcean(q, T);
    else if (m == 4) col = sMeadow(q, T);
    else if (m == 5) col = sMist(q, T);
    else if (m == 6) col = sRain(q, T);
    else if (m == 7) col = sSnow(q, T);
    else if (m == 8) col = sFireflies(q, T);
    else if (m == 9) col = sEarth(q, T);
    else if (m == 10) col = sCity(q, T);
    else if (m == 11) col = sThreads(q, T, e);
    else if (m == 12) col = sStorm(q, T);
    else if (m == 13) col = sClouds(q, T);
    else col = sSynth(q, T);

    col *= 1.0 + 0.08 * e;
    vec2 p = vec2(q.x / ASP, q.y);
    col *= mix(1.0, 1.0 - 1.2 * dot(p, p), opt.y);
    col *= opt.z;
    // fixed sub-LSB dither: dark gradients don't band
    col += (hash(gl_FragCoord.xy) + hash(gl_FragCoord.xy + 17.3) - 1.0) / 255.0;
    fragColor = vec4(clamp(col, 0.0, 1.0), 1.0) * qt_Opacity;
}
