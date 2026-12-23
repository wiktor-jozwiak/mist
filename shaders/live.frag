#version 440
// Live wallpaper (components/LiveWall.qml), rendered at half resolution: soft "glow" scenes in the
// style of ~/Obrazy/Tapety/glow-*.png, dark enough for the white desktop widgets on top.
// mode 3 silk (folded light bands), 5 horizon (sky + sea, sun / moon at `sun`), 9 topographic contours,
// 12 dunes, 14 mountains with valley fog (sun / moon at `sun`). The missing numbers were scenes since removed
// (landscapes: scenic.frag).
// c0 = base / shadow, c1..c3 = lights. opt = stars, vignette, brightness, music energy (0..1).
// sun = x, y (0..1 of the frame), disc size, strength (horizon mode; < 0 = moon).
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

float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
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

vec3 silk(vec2 p, float t) {
    vec3 col = c0.rgb;
    float n = fbm(p * 0.8 + vec2(t * 0.6, -t * 0.4));
    for (int k = 0; k < 3; k++) {
        float o = float(k);
        float y = p.y + 0.25 * sin(p.x * (1.4 + 0.3 * o) + t * (1.2 - 0.25 * o) + o * 2.1) + 0.35 * (n - 0.5) - 0.18 * (o - 1.0);
        float fold = exp(-y * y * (18.0 + 10.0 * o));
        float sheen = pow(fold, 6.0);
        vec3 lc = k == 0 ? c1.rgb : k == 1 ? c2.rgb : c3.rgb;
        col += lc * (fold * 0.75 + sheen * 0.5);
    }
    return col;
}

// sky + sea: gradient sky (c1 zenith -> c3 horizon), sun / moon glow, layered waves with a glitter road
vec3 horizon(vec2 uv, vec2 p, float asp, float t) {
    float hy = 0.64;
    vec2 sp = vec2((sun.x - 0.5) * asp, sun.y - 0.5);
    float moon = sun.w < 0.0 ? 1.0 : 0.0;
    float sw = abs(sun.w);
    vec3 col;
    if (uv.y < hy) {
        float k = pow(uv.y / hy, 1.6);
        col = mix(c1.rgb, c3.rgb, k) * 1.25;
        // slow high clouds
        float cl = fbm(vec2(p.x * 1.5 + t * 0.4, p.y * 5.0 - t * 0.1));
        col = mix(col, mix(c2.rgb, c3.rgb, k), smoothstep(0.5, 0.85, cl) * 0.35 * (0.4 + k));
        float d = length(p - sp);
        col += mix(c3.rgb, vec3(1.0, 0.95, 0.85), 0.4) * sw * (0.35 * exp(-d * d * 6.0) + 0.6 * exp(-d * d * 60.0));
        col += mix(vec3(1.0, 0.93, 0.8), vec3(0.85, 0.9, 1.0), moon) * sw * smoothstep(sun.z, sun.z * 0.8, d);
    } else {
        float depth = (uv.y - hy) / (1.0 - hy);
        col = mix(mix(c3.rgb, c2.rgb, 0.5), c0.rgb * 1.3, pow(depth, 0.7));
        // waves: perspective-squashed noise lines moving toward the viewer
        float z = 1.0 / (depth + 0.04);
        vec2 wp = vec2(p.x * z * 0.6, z * 1.2 - t * 6.0);
        float w = fbm(wp * vec2(1.0, 0.6) + vec2(t * 0.8, 0.0));
        float crest = smoothstep(0.55, 0.8, w);
        col += c2.rgb * crest * 0.25 * (1.0 - depth * 0.6);
        // glitter road below the sun / moon
        float road = exp(-pow((p.x - sp.x) * (2.0 + depth * 6.0), 2.0));
        float gl = smoothstep(0.62, 0.9, noise(vec2(p.x * 90.0 * (0.3 + depth), z * 6.0 - t * 14.0)));
        col += mix(c3.rgb, vec3(1.0), 0.5) * sw * road * (0.25 + gl * 0.9) * (1.0 - depth * 0.5) * step(sp.y, hy - 0.5 + 0.02);
    }
    // haze on the horizon line
    col += c3.rgb * 0.4 * exp(-pow((uv.y - hy) * 22.0, 2.0));
    return col;
}

// ---------------------------------------------------------------- topographic contours
vec3 topo(vec2 p, float t) {
    vec2 q = p * 1.3 + vec2(t * 0.25, -t * 0.15);
    float f = fbm(q + 0.35 * vec2(fbm(q * 0.7 + t * 0.2), fbm(q * 0.7 - t * 0.2 + 3.0)));
    vec3 col = mix(c0.rgb, c1.rgb, smoothstep(0.2, 0.8, f) * 0.8);
    float v = f * 16.0;
    float w = fwidth(v);
    float line = 1.0 - smoothstep(0.5 * w, 1.5 * w, abs(fract(v + 0.5) - 0.5));
    float major = 1.0 - smoothstep(0.5 * w, 1.8 * w, abs(fract(v / 4.0 + 0.5) - 0.5) * 4.0);
    col += mix(c2.rgb, c3.rgb, smoothstep(0.3, 0.8, f)) * (line * 0.2 + major * 0.32);
    return col;
}

// ---------------------------------------------------------------- dunes at dusk
vec3 dunes(vec2 p, float t, inout float sm) {
    float k = clamp(p.y + 0.5, 0.0, 1.0);
    vec3 col = mix(c1.rgb, c3.rgb, smoothstep(0.0, 0.6, k));
    vec2 sp2 = vec2(0.35, -0.02);
    col += c3.rgb * 0.4 * exp(-dot(p - sp2, p - sp2) * 8.0);
    sm = 1.0 - smoothstep(-0.25, 0.0, p.y);
    for (int i = 0; i < 4; i++) {
        float L = float(i);
        float x = p.x * (1.2 + L * 0.5) + L * 3.7 + t * (0.05 + 0.08 * L);
        float y0 = -0.02 + L * 0.1 + 0.06 * sin(x * 1.3) + 0.04 * sin(x * 2.7 + 1.0) + 0.02 * fbm(vec2(x * 2.0, L)) - 0.05 * abs(sin(x * 1.1 + 0.5));
        if (p.y > y0) {
            float slope = 0.078 * cos(x * 1.3) + 0.108 * cos(x * 2.7 + 1.0);
            float lit = clamp(0.5 + slope * 4.0, 0.0, 1.0);
            vec3 sand = mix(c2.rgb, c3.rgb, lit * 0.6) * (1.0 - 0.15 * L);
            float rip = 0.5 + 0.5 * sin((p.x * 60.0 + (p.y - y0) * 120.0 + noise(p * 8.0) * 6.0) * (1.0 + L * 0.3));
            sand *= 0.92 + 0.08 * rip;
            float haze = exp(-(p.y - y0) * 40.0) * noise(vec2(p.x * 10.0 - t * 12.0, L));
            col = mix(c0.rgb, sand, 0.85 - 0.15 * L) + c3.rgb * haze * 0.15;
        }
    }
    return col;
}

// ---------------------------------------------------------------- mountains, valley fog, sun / moon
float ridged(float x, float L) {
    float r = 0.0, a = 0.5, f = 1.0;
    for (int i = 0; i < 4; i++) { r += a * (1.0 - abs(noise(vec2(x * f, L * 7.0)) * 2.0 - 1.0)); f *= 2.1; a *= 0.5; }
    return r;
}
vec3 mountains(vec2 uv, vec2 p, float asp, float t, inout float sm) {
    float k = clamp(uv.y / 0.7, 0.0, 1.0);
    vec3 col = mix(c1.rgb, c3.rgb, pow(k, 1.5)) * 1.15;
    vec2 sp = vec2((sun.x - 0.5) * asp, sun.y - 0.5);
    float sw = abs(sun.w);
    float moon = sun.w < 0.0 ? 1.0 : 0.0;
    float d = length(p - sp);
    col += mix(c3.rgb, vec3(1.0, 0.95, 0.85), 0.4) * sw * (0.3 * exp(-d * d * 6.0) + 0.5 * exp(-d * d * 60.0));
    col += mix(vec3(1.0, 0.93, 0.8), vec3(0.85, 0.9, 1.0), moon) * sw * smoothstep(sun.z, sun.z * 0.8, d);
    sm = 1.0 - k;
    for (int i = 0; i < 5; i++) {
        float L = float(i);
        float x = p.x * (1.0 + L * 0.6) + L * 5.3 + t * 0.04 * (L + 1.0);
        float y0 = 0.02 + L * 0.075 - 0.28 * ridged(x, L) * (1.0 - L * 0.12);
        if (p.y > y0) {
            vec3 lc = mix(mix(c3.rgb, c1.rgb, 0.5) * 0.85, c0.rgb, L / 4.0);
            float fogA = smoothstep(y0, y0 + 0.18, p.y) * fbm(vec2(p.x * 2.0 - t * (0.5 + 0.2 * L), p.y * 4.0 + L)) * (0.55 - 0.08 * L);
            col = mix(lc, mix(c3.rgb, c1.rgb, 0.4) * 0.9, fogA);
            sm = 0.0;
        }
    }
    return col;
}

void main() {
    vec2 uv = qt_TexCoord0;
    float asp = size.x / max(size.y, 1.0);
    vec2 p = vec2((uv.x - 0.5) * asp, uv.y - 0.5);
    float t = time * 0.045;
    float e = opt.w;
    int m = int(mode + 0.5);
    float sm = 1.0;                     // where the generic stars may show (sky)
    vec3 col;
    if (m == 3) col = silk(p, t);
    else if (m == 5) { col = horizon(uv, p, asp, t); sm = max(0.0, 1.0 - uv.y / 0.64); }
    else if (m == 9) col = topo(p, t);
    else if (m == 12) col = dunes(p, t, sm);
    else { col = mountains(uv, p, asp, t, sm); }

    // stars: sparse cells, each with its own twinkle
    if (opt.x > 0.0 && sm > 0.0) {
        vec2 g = uv * size / 3.0;
        vec2 id = floor(g), f = fract(g) - 0.5;
        float h = hash(id);
        float s = step(0.985, h) * smoothstep(0.35, 0.0, length(f));
        s *= 0.55 + 0.45 * sin(time * (0.6 + 2.0 * fract(h * 37.0)) + h * 60.0);
        col += vec3(0.85, 0.9, 1.0) * s * opt.x * sm;
    }
    // music: a gentle, slow lift of the scene (the level is already a smoothed loudness)
    col *= 1.0 + 0.12 * e;
    col += c3.rgb * e * 0.04 * exp(-dot(p, p) * 2.5);
    // vignette keeps the edges calm and the centre (the widgets) in a soft light
    col *= mix(1.0, 1.0 - 0.55 * dot(p / vec2(asp, 1.0), p / vec2(asp, 1.0)) * 2.2, opt.y);
    col *= opt.z;
    // fixed sub-LSB dither so the dark gradients don't band (drawn straight at full resolution)
    col += (hash(gl_FragCoord.xy) + hash(gl_FragCoord.xy + 17.3) - 1.0) / 255.0;
    fragColor = vec4(col, 1.0) * qt_Opacity;
}
