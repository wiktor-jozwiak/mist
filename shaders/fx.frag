#version 440
// Lively live wallpapers (components/LiveWall.qml when a preset has shader: "fx"). Same uniform block as
// live.frag. Coordinates: q with y UP, height = 1, x = +-aspect / 2; T = seconds (tempo-scaled).
// mode 22 classic aurora over a lake, 25 ringed planet, 27 the deep (jellyfish), 28 total eclipse. The missing numbers were scenes since
// removed or redrawn (scenic.frag, vivid.frag).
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
float stars(vec2 q, float sc, float t) {
    vec2 g = q * sc;
    vec2 id = floor(g), f = fract(g) - 0.5;
    float h = hash(id);
    if (h < 0.92) return 0.0;
    vec2 o = (hash2(id) - 0.5) * 0.6;
    float tw = 0.55 + 0.45 * sin(t * (0.8 + 2.5 * fract(h * 91.0)) + h * 40.0);
    return smoothstep(0.08 + 0.06 * fract(h * 13.0), 0.0, length(f - o)) * tw;
}

// ---------------------------------------------------------------- 22: classic aurora over a lake (the detailed one is in vivid.frag)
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

void main() {
    vec2 uv = qt_TexCoord0;
    float asp = size.x / max(size.y, 1.0);
    vec2 q = vec2((uv.x - 0.5) * asp, 0.5 - uv.y);
    AA = 1.0 / max(size.y, 1.0);
    float T = time;
    float e = opt.w;
    int m = int(mode + 0.5);
    vec3 col;
    if (m == 22) col = sAuroraLake(q, T);
    else if (m == 25) col = sPlanet(q, T);
    else if (m == 27) col = sDeep(q, T);
    else col = sEclipse(q, T);

    col *= 1.0 + 0.1 * e;
    vec2 p = vec2(q.x / asp, q.y);
    col *= mix(1.0, 1.0 - 1.2 * dot(p, p), opt.y);
    col *= opt.z;
    // fixed sub-LSB dither: dark gradients don't band
    col += (hash(gl_FragCoord.xy) + hash(gl_FragCoord.xy + 17.3) - 1.0) / 255.0;
    fragColor = vec4(max(col, 0.0), 1.0) * qt_Opacity;
}
