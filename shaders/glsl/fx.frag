#version 150

struct buf
{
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

uniform buf _516;

in vec2 qt_TexCoord0;
out vec4 fragColor;
float AA;

float hash(vec2 p)
{
    vec3 q = fract(p.xyx * 0.103100001811981201171875);
    q += vec3(dot(q, q.yzx + vec3(33.3300018310546875)));
    return fract((q.x + q.y) * q.z);
}

vec3 sWarp(vec2 q, float T)
{
    float r = length(q);
    float a = atan(q.y, q.x);
    vec3 col = _516.c0.xyz + ((_516.c1.xyz * 0.3499999940395355224609375) * exp((-r) * 5.0));
    for (int l = 0; l < 3; l++)
    {
        float L = float(l);
        float n = 120.0 + (70.0 * L);
        float ai = floor(((a / 6.283185482025146484375) + 0.5) * n);
        vec2 param = vec2(ai, L + 1.0);
        float h = hash(param);
        if (h < 0.3499999940395355224609375)
        {
            continue;
        }
        float ac = (((ai + 0.5) / n) * 6.283185482025146484375) - 3.1415927410125732421875;
        float da = abs(a - ac) * r;
        float z = fract((h * 7.0) + ((T * (0.180000007152557373046875 + (0.100000001490116119384765625 * L))) * (0.60000002384185791015625 + h)));
        float rs = (z * z) * 1.2999999523162841796875;
        float len = 0.0199999995529651641845703125 + ((0.300000011920928955078125 * z) * z);
        float on = smoothstep(rs - len, rs - (len * 0.60000002384185791015625), r) * smoothstep(rs, rs - 0.00999999977648258209228515625, r);
        col += (((mix(_516.c2.xyz, _516.c3.xyz, vec3(fract(h * 5.0))) * on) * smoothstep(0.00120000005699694156646728515625 + (0.0030000000260770320892333984375 * z), 0.0, da)) * (0.25 + (0.89999997615814208984375 * z)));
    }
    return col;
}

vec2 rot(vec2 p, float a)
{
    float c = cos(a);
    float s = sin(a);
    return vec2((c * p.x) - (s * p.y), (s * p.x) + (c * p.y));
}

vec3 sTunnel(inout vec2 q, float T)
{
    vec2 param = q;
    float param_1 = 0.119999997317790985107421875 * sin(T * 0.10999999940395355224609375);
    q = rot(param, param_1);
    vec2 c = q + (vec2(sin(T * 0.189999997615814208984375), cos(T * 0.1500000059604644775390625)) * 0.039999999105930328369140625);
    vec2 a = abs(c);
    float rh = max(max((a.x * 0.866025388240814208984375) + (a.y * 0.5), a.y), 0.0030000000260770320892333984375);
    float z = (0.20000000298023223876953125 / rh) + (T * 0.89999997615814208984375);
    float id = floor(z);
    float fz = fract(z);
    float near = smoothstep(0.0, 0.300000011920928955078125, rh);
    float ang = atan(c.y, c.x);
    vec3 col = mix(_516.c0.xyz, _516.c1.xyz * 0.550000011920928955078125, vec3(near));
    col += (((_516.c1.xyz * 0.180000007152557373046875) * near) * smoothstep(0.4199999868869781494140625, 0.5, abs(fract(z * 3.0) - 0.5)));
    float seam = abs(fract((ang / 6.283185482025146484375) * 6.0) - 0.5);
    col += (((_516.c2.xyz * 0.070000000298023223876953125) * near) * smoothstep(0.4880000054836273193359375, 0.5, seam));
    float d = min(fz, 1.0 - fz);
    vec3 rc = mix(_516.c2.xyz, _516.c3.xyz, vec3(step(0.5, fract(id * 0.5))));
    float pulse = 0.60000002384185791015625 + (0.60000002384185791015625 * smoothstep(0.699999988079071044921875, 1.0, (sin((id * 0.89999997615814208984375) - (T * 1.60000002384185791015625)) * 0.5) + 0.5));
    float px = ((0.20000000298023223876953125 / (rh * rh)) * AA) * 1.5;
    col += (((rc * ((smoothstep(px + 0.01200000010430812835693359375, 0.0, d) * 1.0) + (exp((-d) * 9.0) * 0.2199999988079071044921875))) * smoothstep(0.0, 0.119999997317790985107421875, rh)) * pulse);
    vec2 g = vec2((ang / 6.283185482025146484375) * 48.0, z * 1.5);
    vec2 gi = floor(g);
    vec2 gf = fract(g);
    vec2 param_2 = gi;
    float h = hash(param_2);
    col += (((((mix(_516.c2.xyz, vec3(1.0), vec3(0.5)) * step(0.89999997615814208984375, h)) * smoothstep(0.25, 0.0, length((gf - vec2(0.5)) * vec2(1.0, 0.3499999940395355224609375)))) * near) * 0.5) * smoothstep(0.4199999868869781494140625, 0.2199999988079071044921875, rh));
    col += (((_516.c3.xyz * 0.3499999940395355224609375) * exp((-rh) * 14.0)) + ((_516.c2.xyz * 0.180000007152557373046875) * exp((-rh) * 5.0)));
    return col;
}

vec3 sCode(vec2 uv, float T)
{
    vec2 px = uv * _516.size;
    vec2 cell = vec2(14.0, 18.0);
    vec2 id = floor(px / cell);
    vec2 f = fract(px / cell);
    float rows = _516.size.y / cell.y;
    vec3 col = _516.c0.xyz;
    float _1102;
    for (int l = 0; l < 2; l++)
    {
        float L = float(l);
        vec2 lid = id + vec2(L * 0.5, 0.0);
        vec2 param = vec2(lid.x, 3.0 + L);
        float h = hash(param);
        float sp = (5.0 + (9.0 * h)) * (1.0 - (0.4000000059604644775390625 * L));
        float head = mod((T * sp) + (h * 200.0), rows + 40.0);
        float d = head - id.y;
        if ((d >= 0.0) && (d < 30.0))
        {
            _1102 = exp((-d) * 0.10999999940395355224609375);
        }
        else
        {
            _1102 = 0.0;
        }
        float b = _1102;
        vec2 gp = floor(f * vec2(5.0, 7.0));
        vec2 param_1 = lid;
        vec2 param_2 = (gp + (lid * 7.0)) + vec2(floor((T * 1.5) + (hash(param_1) * 10.0)) * 13.0);
        float glyph = step(0.449999988079071044921875, hash(param_2));
        glyph *= (((step(0.5, gp.x) * step(gp.x, 3.5)) * step(0.5, gp.y)) * step(gp.y, 5.5));
        float k = (L > 0.5) ? 0.3499999940395355224609375 : 1.0;
        col += ((((_516.c2.xyz * glyph) * b) * 0.85000002384185791015625) * k);
        col += (((((_516.c3.xyz * glyph) * step(0.0, d)) * step(d, 1.0)) * 0.89999997615814208984375) * k);
        if (L < 0.5)
        {
            break;
        }
    }
    return col;
}

vec3 pal(float t)
{
    vec3 _510;
    if (t < 0.5)
    {
        _510 = mix(_516.c1.xyz, _516.c2.xyz, vec3(t * 2.0));
    }
    else
    {
        _510 = mix(_516.c2.xyz, _516.c3.xyz, vec3((t * 2.0) - 1.0));
    }
    return _510;
}

vec3 sPlasma(vec2 q, float T)
{
    float t = T * 0.3499999940395355224609375;
    float v = ((sin((q.x * 5.0) + t) + sin((q.y * 6.0) - (t * 0.800000011920928955078125))) + sin(((q.x + q.y) * 4.0) + (t * 0.60000002384185791015625))) + sin((length(q - vec2(0.3499999940395355224609375 * sin(t * 0.5), 0.20000000298023223876953125 * cos(t * 0.699999988079071044921875))) * 10.0) - (t * 1.39999997615814208984375));
    v = 0.5 + (0.125 * v);
    float param = fract(v + (t * 0.0500000007450580596923828125));
    vec3 col = pal(param);
    col *= (0.550000011920928955078125 + (0.449999988079071044921875 * smoothstep(0.20000000298023223876953125, 0.89999997615814208984375, 0.5 + (0.5 * sin((v * 6.283185482025146484375) * 2.0)))));
    return mix(_516.c0.xyz, col, vec3(0.550000011920928955078125));
}

float _noise(vec2 p)
{
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = (f * f) * (vec2(3.0) - (f * 2.0));
    vec2 param = i;
    vec2 param_1 = i + vec2(1.0, 0.0);
    vec2 param_2 = i + vec2(0.0, 1.0);
    vec2 param_3 = i + vec2(1.0);
    return mix(mix(hash(param), hash(param_1), u.x), mix(hash(param_2), hash(param_3), u.x), u.y);
}

float fbm(inout vec2 p)
{
    float v = 0.0;
    float a = 0.5;
    mat2 m = mat2(vec2(1.60000002384185791015625, 1.2000000476837158203125), vec2(-1.2000000476837158203125, 1.60000002384185791015625));
    for (int i = 0; i < 5; i++)
    {
        vec2 param = p;
        v += (a * _noise(param));
        p = m * p;
        a *= 0.5;
    }
    return v;
}

vec3 sStorm(vec2 q, float T)
{
    float P = 7.0;
    float k = floor(T / P);
    float e = T - (k * P);
    vec2 param = vec2(k, 3.7000000476837158203125);
    float h = hash(param);
    float hx = (_516.size.x / max(_516.size.y, 1.0)) * 0.5;
    vec2 fp = vec2(((h - 0.5) * 1.5) * hx, 0.20000000298023223876953125 + (0.119999997317790985107421875 * fract(h * 7.0)));
    float fl = ((exp((-e) * 4.0) * 0.800000011920928955078125) + (0.699999988079071044921875 * exp((-abs(e - 0.2199999988079071044921875)) * 25.0))) * step(0.3300000131130218505859375, fract(h * 13.0));
    vec3 col = mix(_516.c1.xyz * 1.10000002384185791015625, _516.c0.xyz, vec3(smoothstep(-0.25, 0.5, q.y)));
    vec2 cp = (q * vec2(0.89999997615814208984375, 2.0)) + vec2(T * 0.01200000010430812835693359375, 0.0);
    vec2 param_1 = (cp * 2.0) + vec2(0.0, T * 0.008000000379979610443115234375);
    float _1370 = fbm(param_1);
    float cl = _1370;
    vec2 param_2 = ((cp * 5.0) - vec2(T * 0.02500000037252902984619140625, 0.0)) + vec2(7.0);
    float _1382 = fbm(param_2);
    float cl2 = _1382;
    float dens = smoothstep(0.300000011920928955078125, 0.75, (cl * 0.800000011920928955078125) + (cl2 * 0.300000011920928955078125)) * smoothstep(-0.119999997317790985107421875, 0.20000000298023223876953125, q.y);
    float lit = exp((-length((q - fp) * vec2(0.699999988079071044921875, 1.5))) * 3.5) * fl;
    vec3 cc = mix(_516.c1.xyz * 0.75, _516.c2.xyz * 1.7000000476837158203125, vec3(smoothstep(0.300000011920928955078125, 0.800000011920928955078125, cl2))) + ((_516.c3.xyz * lit) * (0.5 + cl2));
    cc += ((_516.c3.xyz * 0.0500000007450580596923828125) * smoothstep(0.300000011920928955078125, -0.0500000007450580596923828125, q.y));
    col = mix(col, cc, vec3(dens));
    col += ((_516.c3.xyz * 0.100000001490116119384765625) * lit);
    float bf = (exp((-e) * 7.0) * step(0.3300000131130218505859375, fract(h * 13.0))) * step(0.5, fract(h * 29.0));
    bool _1472 = bf > 0.0199999995529651641845703125;
    bool _1480;
    if (_1472)
    {
        _1480 = q.y < fp.y;
    }
    else
    {
        _1480 = _1472;
    }
    bool _1487;
    if (_1480)
    {
        _1487 = q.y > (-0.23999999463558197021484375);
    }
    else
    {
        _1487 = _1480;
    }
    if (_1487)
    {
        float s = (fp.y - q.y) / (fp.y + 0.23999999463558197021484375);
        vec2 param_3 = vec2(q.y * 5.0, k);
        float _1510 = fbm(param_3);
        vec2 param_4 = vec2(q.y * 40.0, k);
        float bx = ((fp.x + ((0.07999999821186065673828125 * (_1510 - 0.5)) * 2.0)) + (0.014999999664723873138427734375 * (_noise(param_4) - 0.5))) + ((s * 0.0500000007450580596923828125) * (h - 0.5));
        float d = abs(q.x - bx);
        col += ((mix(_516.c3.xyz, vec3(1.0), vec3(0.5)) * ((exp((-d) * 1400.0) * 1.2999999523162841796875) + (exp((-d) * 70.0) * 0.180000007152557373046875))) * bf);
    }
    vec2 param_5 = vec2(q.x * 6.0, 1.0);
    float h1 = ((-0.20000000298023223876953125) + (0.0350000001490116119384765625 * sin((q.x * 2.2999999523162841796875) + 1.0))) + (0.0199999995529651641845703125 * _noise(param_5));
    vec2 param_6 = vec2(q.x * 9.0, 5.0);
    float h2 = ((-0.2899999916553497314453125) + (0.039999999105930328369140625 * sin((q.x * 1.7000000476837158203125) + 4.0))) + (0.014999999664723873138427734375 * _noise(param_6));
    col = mix(col, mix(_516.c0.xyz, _516.c1.xyz, vec3(0.449999988079071044921875)) + ((_516.c3.xyz * 0.0500000007450580596923828125) * fl), vec3(smoothstep(h1 + AA, h1 - AA, q.y)));
    bool _1626 = q.y < h1;
    bool _1633;
    if (_1626)
    {
        _1633 = q.y > h2;
    }
    else
    {
        _1633 = _1626;
    }
    if (_1633)
    {
        vec2 wg = vec2(q.x * 90.0, q.y * 140.0);
        vec2 param_7 = floor(wg);
        float wh = hash(param_7);
        col += ((((vec3(0.550000011920928955078125, 0.4124999940395355224609375, 0.247500002384185791015625) * step(0.98500001430511474609375, wh)) * step(abs(fract(wg.x) - 0.5), 0.300000011920928955078125)) * step(abs(fract(wg.y) - 0.5), 0.300000011920928955078125)) * smoothstep(h1 - 0.0599999986588954925537109375, h1 - 0.00999999977648258209228515625, q.y));
    }
    col = mix(col, (_516.c0.xyz * 0.60000002384185791015625) + ((_516.c3.xyz * 0.039999999105930328369140625) * fl), vec3(smoothstep(h2 + AA, h2 - AA, q.y)));
    for (int i = 0; i < 2; i++)
    {
        float fi = float(i);
        vec2 rp = q;
        rp.x += (rp.y * 0.20000000298023223876953125);
        vec2 rg = vec2(rp.x * (60.0 + (50.0 * fi)), (rp.y * (2.5 + (2.0 * fi))) + (T * (6.0 + (4.0 * fi))));
        vec2 ri = floor(rg);
        vec2 rf = fract(rg);
        vec2 param_8 = ri + vec2(fi * 17.0);
        float hh = hash(param_8);
        float drop = ((step(0.819999992847442626953125, hh) * smoothstep(0.14000000059604644775390625, 0.0, abs(rf.x - 0.5))) * smoothstep(0.0, 0.3499999940395355224609375, rf.y)) * smoothstep(1.0, 0.64999997615814208984375, rf.y);
        col += (((mix(_516.c2.xyz, _516.c3.xyz, vec3(0.5)) * drop) * (0.0599999986588954925537109375 + (0.0500000007450580596923828125 * fi))) * (1.0 + (3.0 * fl)));
    }
    return col;
}

vec2 hash2(vec2 p)
{
    vec2 param = p;
    vec2 param_1 = p + vec2(19.1900005340576171875);
    return vec2(hash(param), hash(param_1));
}

float stars(vec2 q, float sc, float t)
{
    vec2 g = q * sc;
    vec2 id = floor(g);
    vec2 f = fract(g) - vec2(0.5);
    vec2 param = id;
    float h = hash(param);
    if (h < 0.920000016689300537109375)
    {
        return 0.0;
    }
    vec2 param_1 = id;
    vec2 o = (hash2(param_1) - vec2(0.5)) * 0.60000002384185791015625;
    float tw = 0.550000011920928955078125 + (0.449999988079071044921875 * sin((t * (0.800000011920928955078125 + (2.5 * fract(h * 91.0)))) + (h * 40.0)));
    return smoothstep(0.07999999821186065673828125 + (0.0599999986588954925537109375 * fract(h * 13.0)), 0.0, length(f - o)) * tw;
}

float pine(vec2 p, float H, float W)
{
    bool _1809 = p.y < 0.0;
    bool _1817;
    if (!_1809)
    {
        _1817 = p.y > H;
    }
    else
    {
        _1817 = _1809;
    }
    if (_1817)
    {
        return 0.0;
    }
    float k = p.y / H;
    float tier = fract((k * 4.0) + 0.1500000059604644775390625);
    float w = ((W * (1.0 - k)) * (0.5 + (0.5 * (1.0 - tier)))) + 0.00200000009499490261077880859375;
    float trunk = step(abs(p.x), W * 0.070000000298023223876953125) * step(p.y, H * 0.14000000059604644775390625);
    return max(smoothstep(w + (AA * 1.5), w - (AA * 1.5), abs(p.x)) * step(H * 0.07999999821186065673828125, p.y), trunk);
}

float forest(vec2 q, float ground, float sp, float hmin, float hvar, float seed, float clear)
{
    float t = 0.0;
    float cell = floor(q.x / sp);
    for (int c = -1; c <= 1; c++)
    {
        float id = cell + float(c);
        vec2 param = vec2(id, seed);
        float h = hash(param);
        float px = ((id + 0.5) * sp) + (((h - 0.5) * sp) * 0.60000002384185791015625);
        if (abs(px) < clear)
        {
            continue;
        }
        float H = hmin + (hvar * fract(h * 7.30000019073486328125));
        vec2 param_1 = vec2(q.x - px, q.y - ground);
        float param_2 = H;
        float param_3 = H * 0.300000011920928955078125;
        t = max(t, pine(param_1, param_2, param_3));
    }
    return t;
}

float fill(float d)
{
    return smoothstep(AA, -AA, d);
}

float sdSeg(vec2 p, vec2 a, vec2 b)
{
    vec2 pa = p - a;
    vec2 ba = b - a;
    float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - (ba * h));
}

float flame(vec2 p, float T, float s, float h)
{
    float y = p.y / h;
    if ((y < (-0.1500000059604644775390625)) || (y > 1.39999997615814208984375))
    {
        return 0.0;
    }
    vec2 param = vec2((p.x * 9.0) + s, (p.y * 6.0) - (T * 3.0));
    float _1983 = fbm(param);
    float n = _1983;
    if (abs(p.x) > 0.1599999964237213134765625)
    {
        return 0.0;
    }
    float w = max(((0.300000011920928955078125 * h) * pow(max(1.0 - y, 0.0), 0.75)) * (0.64999997615814208984375 + (0.60000002384185791015625 * n)), 9.9999997473787516355514526367188e-05);
    vec2 param_1 = vec2((p.y * 7.0) - (T * 2.400000095367431640625), s);
    float xx = p.x + ((((0.0500000007450580596923828125 * h) / 0.25) * (_noise(param_1) - 0.5)) * y);
    float body = smoothstep(w, w * 0.1500000059604644775390625, abs(xx));
    return (body * smoothstep(1.0499999523162841796875, 0.5, y + (0.5 * (n - 0.5)))) * smoothstep(-0.119999997317790985107421875, 0.02999999932944774627685546875, y);
}

vec3 sFire(vec2 q, float T)
{
    vec2 base = vec2(0.0, -0.2700000107288360595703125);
    vec2 param = vec2(T * 8.0, 0.0);
    float flick = (0.87999999523162841796875 + ((0.07999999821186065673828125 * sin(T * 7.30000019073486328125)) * sin((T * 3.099999904632568359375) + 1.0))) + (0.0599999986588954925537109375 * (_noise(param) - 0.5));
    vec3 col = mix(_516.c1.xyz, _516.c0.xyz, vec3(smoothstep(-0.20000000298023223876953125, 0.5, q.y)));
    vec2 param_1 = q + vec2(5.0);
    float param_2 = 70.0;
    float param_3 = T;
    col += (((vec3(1.0) * stars(param_1, param_2, param_3)) * 0.550000011920928955078125) * smoothstep(-0.0500000007450580596923828125, 0.3499999940395355224609375, q.y));
    float lr = length(((q - base) - vec2(0.0, 0.0599999986588954925537109375)) * vec2(0.75, 1.0));
    vec3 glow = ((_516.c3.xyz * exp((-lr) * 3.0)) * 0.60000002384185791015625) * flick;
    vec2 param_4 = q;
    float param_5 = -0.1599999964237213134765625;
    float param_6 = 0.054999999701976776123046875;
    float param_7 = 0.119999997317790985107421875;
    float param_8 = 0.100000001490116119384765625;
    float param_9 = 1.0;
    float param_10 = 0.0;
    float f1 = forest(param_4, param_5, param_6, param_7, param_8, param_9, param_10);
    col = mix(col, (mix(_516.c1.xyz, _516.c0.xyz, vec3(0.3499999940395355224609375)) * 1.14999997615814208984375) + (glow * 0.25), vec3(f1));
    vec2 param_11 = q;
    float param_12 = -0.23999999463558197021484375;
    float param_13 = 0.10999999940395355224609375;
    float param_14 = 0.2599999904632568359375;
    float param_15 = 0.20000000298023223876953125;
    float param_16 = 2.0;
    float param_17 = 0.300000011920928955078125;
    float f2 = forest(param_11, param_12, param_13, param_14, param_15, param_16, param_17);
    col = mix(col, (_516.c0.xyz * 0.449999988079071044921875) + (glow * 0.5), vec3(f2));
    vec2 param_18 = vec2(q.x * 7.0, 3.0);
    float gy = (-0.2199999988079071044921875) + (0.00999999977648258209228515625 * _noise(param_18));
    if (q.y < gy)
    {
        col = ((_516.c0.xyz * 0.75) + (_516.c1.xyz * 0.1500000059604644775390625)) + ((glow * 1.10000002384185791015625) * smoothstep(-0.5, gy, q.y));
    }
    else
    {
        col += (glow * 0.449999988079071044921875);
    }
    for (int i = 0; i < 9; i++)
    {
        float a = ((float(i) / 9.0) * 6.283185482025146484375) + 0.300000011920928955078125;
        vec2 sp = base + vec2(cos(a) * 0.104999996721744537353515625, (sin(a) * 0.02199999988079071044921875) - 0.0040000001899898052215576171875);
        float d = length((q - sp) * vec2(1.0, 1.60000002384185791015625)) - 0.01600000075995922088623046875;
        float lit = 0.4000000059604644775390625 + (0.60000002384185791015625 * smoothstep(-0.0199999995529651641845703125, 0.0199999995529651641845703125, ((-(q.x - sp.x)) * sign(sp.x)) + (q.y - sp.y)));
        float param_19 = d;
        col = mix(col, mix(_516.c0.xyz * 0.699999988079071044921875, _516.c3.xyz * 0.449999988079071044921875, vec3(lit * 0.5)) * flick, vec3(fill(param_19) * step(sin(a), 0.20000000298023223876953125)));
    }
    vec2 param_20 = q;
    vec2 param_21 = base + vec2(-0.07500000298023223876953125, -0.01200000010430812835693359375);
    vec2 param_22 = base + vec2(0.0599999986588954925537109375, 0.0199999995529651641845703125);
    vec2 param_23 = q;
    vec2 param_24 = base + vec2(0.07500000298023223876953125, -0.01200000010430812835693359375);
    vec2 param_25 = base + vec2(-0.0599999986588954925537109375, 0.0199999995529651641845703125);
    float lg = min(sdSeg(param_20, param_21, param_22), sdSeg(param_23, param_24, param_25)) - 0.010999999940395355224609375;
    float param_26 = lg;
    col = mix(col, vec3(0.119999997317790985107421875, 0.0599999986588954925537109375, 0.039999999105930328369140625) + (((_516.c2.xyz * 0.5) * smoothstep(0.0, 0.02999999932944774627685546875, (q.y - base.y) + 0.00999999977648258209228515625)) * flick), vec3(fill(param_26)));
    col += ((((_516.c2.xyz * 0.800000011920928955078125) * exp((-abs(lg)) * 120.0)) * smoothstep(-0.0199999995529651641845703125, 0.02999999932944774627685546875, q.y - base.y)) * flick);
    for (int i_1 = 0; i_1 < 9; i_1++)
    {
        float a_1 = ((float(i_1) / 9.0) * 6.283185482025146484375) + 0.300000011920928955078125;
        vec2 sp_1 = base + vec2(cos(a_1) * 0.104999996721744537353515625, (sin(a_1) * 0.02199999988079071044921875) - 0.0040000001899898052215576171875);
        float d_1 = length((q - sp_1) * vec2(1.0, 1.60000002384185791015625)) - 0.01600000075995922088623046875;
        float lit_1 = 0.4000000059604644775390625 + (0.60000002384185791015625 * smoothstep(-0.0199999995529651641845703125, 0.0199999995529651641845703125, (q.y - sp_1.y) - ((q.x - sp_1.x) * sign(sp_1.x))));
        float param_27 = d_1;
        float param_28 = d_1;
        col = mix(col, mix(_516.c0.xyz * 0.699999988079071044921875, _516.c3.xyz * 0.5, vec3(lit_1 * 0.60000002384185791015625)) * flick, vec3(((fill(param_27) * step(0.20000000298023223876953125, sin(a_1))) * 0.0) + (fill(param_28) * step(sin(a_1), -0.20000000298023223876953125))));
    }
    vec2 fp = (q - base) - vec2(0.0, 0.004999999888241291046142578125);
    vec2 param_29 = fp;
    float param_30 = T;
    float param_31 = 0.0;
    float param_32 = 0.25;
    vec2 param_33 = fp + vec2(0.0350000001490116119384765625, 0.0);
    float param_34 = T * 1.10000002384185791015625;
    float param_35 = 4.0;
    float param_36 = 0.17000000178813934326171875;
    vec2 param_37 = fp - vec2(0.039999999105930328369140625, 0.0);
    float param_38 = T * 0.949999988079071044921875;
    float param_39 = 9.0;
    float param_40 = 0.189999997615814208984375;
    float f = max(flame(param_29, param_30, param_31, param_32), max(flame(param_33, param_34, param_35, param_36), flame(param_37, param_38, param_39, param_40)));
    vec3 fc = mix(_516.c2.xyz, _516.c3.xyz, vec3(smoothstep(0.1500000059604644775390625, 0.699999988079071044921875, f)));
    fc = mix(fc, vec3(1.0, 0.949999988079071044921875, 0.819999992847442626953125), vec3(smoothstep(0.75, 1.0, f)));
    col = mix(col, fc * 1.14999997615814208984375, vec3(smoothstep(0.0, 0.300000011920928955078125, f)));
    col += ((_516.c2.xyz * 0.25) * f);
    float sy = (q.y - base.y) - 0.20000000298023223876953125;
    vec2 param_41 = vec2((q.x * 5.0) - (sy * 1.5), (sy * 3.0) - (T * 0.4000000059604644775390625));
    float _2550 = fbm(param_41);
    float sm = ((_2550 * smoothstep(0.0, 0.1500000059604644775390625, sy)) * smoothstep(0.699999988079071044921875, 0.20000000298023223876953125, sy)) * exp((-abs(q.x - (sy * 0.1500000059604644775390625))) * 7.0);
    col += ((_516.c1.xyz * 0.3499999940395355224609375) * sm);
    for (int i_2 = 0; i_2 < 26; i_2++)
    {
        float fi = float(i_2);
        vec2 param_42 = vec2(fi, 1.2999999523162841796875);
        float hh = hash(param_42);
        float life = 1.39999997615814208984375 + (1.39999997615814208984375 * fract(hh * 7.0));
        float a_2 = mod(T + (hh * 13.0), life) / life;
        vec2 pp = base + vec2(((fract(hh * 3.099999904632568359375) - 0.5) * 0.07999999821186065673828125) + ((0.0500000007450580596923828125 * sin((a_2 * 5.0) + (hh * 20.0))) * a_2), 0.0599999986588954925537109375 + (a_2 * 0.5));
        float d_2 = length(q - pp);
        float b = (1.0 - a_2) * (0.60000002384185791015625 + (0.4000000059604644775390625 * sin((T * 20.0) + fi)));
        col += ((_516.c3.xyz * ((exp((-d_2) * 1100.0) * 1.60000002384185791015625) + (exp((-d_2) * 160.0) * 0.119999997317790985107421875))) * b);
    }
    return col;
}

vec3 fwBursts(vec2 p, float T, float hx)
{
    vec3 acc = vec3(0.0);
    for (int b = 0; b < 5; b++)
    {
        float fb = float(b);
        float P = 4.599999904632568359375 + (fb * 0.550000011920928955078125);
        float tt = T + (fb * 1.7000000476837158203125);
        float cyc = floor(tt / P);
        float a = tt - (cyc * P);
        vec2 param = vec2(fb * 7.099999904632568359375, cyc);
        float h = hash(param);
        vec2 apex = vec2(((h - 0.5) * 1.60000002384185791015625) * hx, 0.0599999986588954925537109375 + (0.2800000011920928955078125 * fract(h * 5.30000019073486328125)));
        vec2 launch = vec2(apex.x + ((fract(h * 9.1000003814697265625) - 0.5) * 0.119999997317790985107421875), -0.23999999463558197021484375);
        float R = 0.10999999940395355224609375 + (0.100000001490116119384765625 * fract(h * 3.7000000476837158203125));
        vec3 bc = mix(_516.c2.xyz, _516.c3.xyz, vec3(fract(h * 11.0)));
        float rise = 1.0;
        if (a < rise)
        {
            float k = a / rise;
            k = 1.0 - ((1.0 - k) * (1.0 - k));
            vec2 pos = mix(launch, apex, vec2(k));
            vec2 prv = mix(launch, apex, vec2(max(k - 0.1500000059604644775390625, 0.0)));
            vec2 param_1 = p;
            vec2 param_2 = prv;
            vec2 param_3 = pos;
            acc += (((_516.c3.xyz * exp((-sdSeg(param_1, param_2, param_3)) * 600.0)) * 0.4000000059604644775390625) + ((vec3(1.0) * exp((-length(p - pos)) * 800.0)) * 0.89999997615814208984375));
            continue;
        }
        float e = a - rise;
        vec2 g = vec2(0.0, -0.01200000010430812835693359375);
        acc += (((bc * 0.100000001490116119384765625) * exp((-length(p - apex)) * 4.0)) * exp((-e) * 1.5));
        if (length((p - apex) - (((g * e) * e) * 0.5)) > ((R * 1.25) + 0.0500000007450580596923828125))
        {
            continue;
        }
        float fade = exp((-e) * 0.949999988079071044921875);
        acc += (((bc * 0.25) * exp((-length(p - apex)) * 18.0)) * exp((-e) * 6.0));
        float e0 = max(e - 0.550000011920928955078125, 0.0);
        for (int k_1 = 0; k_1 < 44; k_1++)
        {
            float fk = float(k_1);
            vec2 param_4 = vec2(fk, cyc + (fb * 3.0));
            float hk = hash(param_4);
            float ang = ((fk / 44.0) * 6.283185482025146484375) + (hk * 0.25);
            float sp = R * (0.7200000286102294921875 + (0.2800000011920928955078125 * hk));
            vec2 dir = vec2(cos(ang), sin(ang));
            vec2 p1 = (apex + ((dir * sp) * (1.0 - exp((-e) * 2.599999904632568359375)))) + ((g * e) * e);
            vec2 p0 = (apex + ((dir * sp) * (1.0 - exp((-e0) * 2.599999904632568359375)))) + ((g * e0) * e0);
            vec2 param_5 = p;
            vec2 param_6 = p0;
            vec2 param_7 = p1;
            float d = sdSeg(param_5, param_6, param_7);
            float tw = 0.550000011920928955078125 + (0.449999988079071044921875 * sin((e * 26.0) + (hk * 40.0)));
            acc += (((bc * ((exp((-d) * 330.0) * 1.10000002384185791015625) + (exp((-d) * 60.0) * 0.070000000298023223876953125))) * fade) * mix(1.0, tw, smoothstep(0.89999997615814208984375, 1.7999999523162841796875, e)));
            acc += ((((mix(bc, vec3(1.0), vec3(0.60000002384185791015625)) * exp((-length(p - p1)) * 1000.0)) * fade) * 0.699999988079071044921875) * smoothstep(0.0500000007450580596923828125, 0.3499999940395355224609375, e));
        }
    }
    return acc;
}

float skyline(vec2 q, float hz, out float win)
{
    float x = q.x * 24.0;
    float id = floor(x);
    vec2 param = vec2(id, 4.0);
    float h = hash(param);
    float top = ((hz + 0.0199999995529651641845703125) + ((0.070000000298023223876953125 * h) * h)) + (0.0599999986588954925537109375 * step(0.89999997615814208984375, h));
    win = 0.0;
    bool _3062 = q.y > top;
    bool _3070;
    if (!_3062)
    {
        _3070 = q.y < hz;
    }
    else
    {
        _3070 = _3062;
    }
    if (_3070)
    {
        return 0.0;
    }
    vec2 wg = vec2(fract(x) * 6.0, (q.y - hz) * 180.0);
    vec2 param_1 = floor(wg) + vec2(id * 13.0);
    win = (((step(0.800000011920928955078125, hash(param_1)) * step(abs(fract(wg.x) - 0.5), 0.25)) * step(abs(fract(wg.y) - 0.5), 0.25)) * step(0.100000001490116119384765625, fract(x))) * step(fract(x), 0.89999997615814208984375);
    return 1.0;
}

vec3 sFireworks(vec2 q, float T)
{
    float hx = (_516.size.x / max(_516.size.y, 1.0)) * 0.5;
    float hz = -0.23999999463558197021484375;
    vec3 col = mix(_516.c1.xyz * 0.60000002384185791015625, _516.c0.xyz, vec3(smoothstep(hz, 0.5, q.y)));
    vec2 param = q + vec2(9.0);
    float param_1 = 70.0;
    float param_2 = T;
    col += (((vec3(1.0) * stars(param, param_1, param_2)) * 0.3499999940395355224609375) * smoothstep(0.0, 0.4000000059604644775390625, q.y));
    if (q.y >= hz)
    {
        vec2 param_3 = q;
        float param_4 = T;
        float param_5 = hx;
        col += fwBursts(param_3, param_4, param_5);
        vec2 param_6 = q;
        float param_7 = hz;
        float param_8;
        float _3179 = skyline(param_6, param_7, param_8);
        float win = param_8;
        float b = _3179;
        col = mix(col, (_516.c0.xyz * 0.800000011920928955078125) + (_516.c1.xyz * 0.100000001490116119384765625), vec3(b));
        col += (vec3(0.550000011920928955078125, 0.439999997615814208984375, 0.2750000059604644775390625) * win);
    }
    else
    {
        float d = hz - q.y;
        vec2 m = vec2(q.x + ((0.006000000052154064178466796875 * sin((q.y * 130.0) + (T * 1.39999997615814208984375))) * (0.4000000059604644775390625 + (d * 4.0))), (2.0 * hz) - q.y);
        vec2 param_9 = m;
        float param_10 = T;
        float param_11 = hx;
        vec3 r = mix(_516.c1.xyz * 0.60000002384185791015625, _516.c0.xyz, vec3(smoothstep(hz, 0.5, m.y))) + fwBursts(param_9, param_10, param_11);
        vec2 param_12 = m;
        float param_13 = hz;
        float param_14;
        float _3260 = skyline(param_12, param_13, param_14);
        float win_1 = param_14;
        float b_1 = _3260;
        r = mix(r, _516.c0.xyz * 0.800000011920928955078125, vec3(b_1)) + ((vec3(0.4000000059604644775390625, 0.319999992847442626953125, 0.20000000298023223876953125) * win_1) * (0.60000002384185791015625 + (0.4000000059604644775390625 * sin((q.y * 300.0) + (T * 2.0)))));
        col = (r * (0.5 - (0.60000002384185791015625 * d))) + (_516.c0.xyz * 0.3499999940395355224609375);
    }
    return col;
}

vec3 sGalaxy(vec2 q, float T)
{
    vec2 param = q + vec2(5.0);
    float param_1 = 60.0;
    float param_2 = T;
    vec3 col = _516.c0.xyz + ((vec3(1.0) * stars(param, param_1, param_2)) * 0.5);
    vec2 param_3 = q;
    float param_4 = 0.4000000059604644775390625;
    vec2 g = rot(param_3, param_4);
    g.y *= 2.0;
    float r = length(g);
    float a = atan(g.y, g.x);
    float sw = (a + (T * 0.039999999105930328369140625)) - (log(r + 0.0199999995529651641845703125) * 2.400000095367431640625);
    float arms = pow(0.5 + (0.5 * cos(sw * 2.0)), 3.0);
    vec2 param_5 = g;
    float param_6 = (T * 0.039999999105930328369140625) - (r * 3.0);
    vec2 param_7 = rot(param_5, param_6) * 6.0;
    float _3361 = fbm(param_7);
    float dust = _3361;
    float dens = (exp((-r) * 3.2000000476837158203125) * (0.25 + (0.949999988079071044921875 * arms))) * (0.4000000059604644775390625 + (0.89999997615814208984375 * dust));
    col += ((mix(_516.c1.xyz, _516.c2.xyz, vec3(arms)) * dens) * 1.39999997615814208984375);
    col += ((_516.c3.xyz * exp((-r) * 18.0)) * 1.10000002384185791015625);
    vec2 param_8 = g * 40.0;
    float param_9 = (T * 0.039999999105930328369140625) * (1.0 + (2.0 / (r + 0.300000011920928955078125)));
    vec2 sp = rot(param_8, param_9);
    vec2 param_10 = floor(sp);
    col += (((vec3(0.89999997615814208984375, 0.89999997615814208984375, 1.0) * step(0.9700000286102294921875, hash(param_10))) * dens) * 1.5);
    return col;
}

vec3 sHole(vec2 q, float T)
{
    float r = length(q);
    vec2 lq = q * (1.0 + (0.01200000010430812835693359375 / max(r * r, 0.0040000001899898052215576171875)));
    vec2 param = lq;
    float param_1 = 60.0;
    float param_2 = T;
    vec3 col = _516.c0.xyz + ((vec3(1.0) * stars(param, param_1, param_2)) * 0.800000011920928955078125);
    vec2 param_3 = lq * 2.0;
    float _3462 = fbm(param_3);
    col += ((_516.c1.xyz * 0.1500000059604644775390625) * _3462);
    vec2 v = vec2(q.x, q.y * 3.599999904632568359375);
    float rr = length(v);
    float ang = atan(v.y, v.x);
    vec2 param_4 = vec2((ang * 3.0) + ((T * 0.5) / (rr + 0.100000001490116119384765625)), rr * 14.0);
    float _3496 = fbm(param_4);
    float swirl = _3496;
    float disk = smoothstep(0.100000001490116119384765625, 0.14000000059604644775390625, rr) * smoothstep(0.550000011920928955078125, 0.20000000298023223876953125, rr);
    float dop = 1.0 + (0.699999988079071044921875 * ((-q.x) / max(rr, 0.0500000007450580596923828125)));
    vec3 hot = mix(_516.c2.xyz, _516.c3.xyz, vec3(smoothstep(0.3499999940395355224609375, 0.119999997317790985107421875, rr)));
    vec3 dc = ((hot * disk) * (0.4000000059604644775390625 + (0.89999997615814208984375 * swirl))) * dop;
    float arc = abs(length(q - vec2(0.0)) - 0.104999996721744537353515625);
    vec2 param_5 = vec2((atan(q.y, q.x) * 4.0) - (T * 0.60000002384185791015625), 1.0);
    float _3557 = fbm(param_5);
    vec3 halo = ((hot * smoothstep(0.02999999932944774627685546875, 0.0, arc)) * 0.800000011920928955078125) * (0.60000002384185791015625 + (0.4000000059604644775390625 * _3557));
    if (q.y > 0.0)
    {
        col += (dc * 0.800000011920928955078125);
    }
    col += halo;
    col = mix(col, vec3(0.0), vec3(smoothstep(0.087999999523162841796875, 0.08200000226497650146484375, r)));
    if (q.y <= 0.0)
    {
        col += dc;
    }
    col += ((hot * 0.60000002384185791015625) * smoothstep(0.0040000001899898052215576171875, 0.0, abs(r - 0.0900000035762786865234375)));
    return col;
}

vec3 sOcean(vec2 q, float T)
{
    float hy = 0.07999999821186065673828125;
    vec3 col = mix(_516.c1.xyz, _516.c0.xyz, vec3(smoothstep(hy, 0.5, q.y)));
    vec2 mc = vec2(0.3499999940395355224609375, 0.2800000011920928955078125);
    col += ((_516.c3.xyz * 0.25) * exp((-length(q - mc)) * 5.0));
    col = mix(col, mix(_516.c3.xyz, vec3(1.0), vec3(0.5)), vec3(smoothstep(0.05200000107288360595703125, 0.048000000417232513427734375, length(q - mc))));
    for (int i = 0; i < 7; i++)
    {
        float fi = float(i);
        float k = fi / 6.0;
        float y0 = (hy - 0.0199999995529651641845703125) - ((k * k) * 0.550000011920928955078125);
        float amp = 0.006000000052154064178466796875 + ((0.0500000007450580596923828125 * k) * k);
        float fr = 14.0 - (10.0 * k);
        float sp = 0.4000000059604644775390625 + (0.60000002384185791015625 * k);
        float x = ((q.x * fr) + (T * sp)) + (fi * 1.7000000476837158203125);
        float yw = y0 + (amp * (sin(x) + (0.3499999940395355224609375 * sin((x * 2.2999999523162841796875) + (T * 0.699999988079071044921875)))));
        if (q.y < yw)
        {
            float depth = yw - q.y;
            vec3 wc = mix(_516.c2.xyz, _516.c0.xyz, vec3(0.3499999940395355224609375 + (0.5 * k))) * (0.85000002384185791015625 + (0.25 * smoothstep(0.02999999932944774627685546875, 0.0, depth)));
            float foam = smoothstep(0.004999999888241291046142578125 + (0.00999999977648258209228515625 * k), 0.0, depth) * smoothstep(0.300000011920928955078125, 1.0, sin(x - 0.60000002384185791015625));
            col = mix(wc, vec3(0.89999997615814208984375, 0.949999988079071044921875, 1.0), vec3(foam * 0.800000011920928955078125));
            col += ((((_516.c3.xyz * 0.25) * exp(-pow((q.x - mc.x) * (3.0 + (6.0 * k)), 2.0))) * smoothstep(0.5, 1.0, sin((x * 3.0) + (q.y * 90.0)))) * (1.0 - k));
        }
    }
    return col;
}

vec3 sKaleido(inout vec2 q, float T)
{
    vec2 param = q;
    float param_1 = T * 0.0500000007450580596923828125;
    q = rot(param, param_1);
    float r = length(q);
    float a = atan(q.y, q.x);
    float n = 8.0;
    float seg = 6.283185482025146484375 / n;
    a = mod(a, seg);
    a = abs(a - (seg * 0.5));
    vec2 p = vec2(cos(a), sin(a)) * r;
    vec2 param_2 = (p * 3.0) + vec2(T * 0.119999997317790985107421875);
    float _3833 = fbm(param_2);
    vec2 param_3 = ((p * 3.0) - vec2(T * 0.100000001490116119384765625)) + vec2(4.0);
    float _3843 = fbm(param_3);
    vec2 w = vec2(_3833, _3843);
    vec2 param_4 = ((p * 4.0) + (w * 2.5)) - vec2(T * 0.07999999821186065673828125, 0.0);
    float _3856 = fbm(param_4);
    float f = _3856;
    float param_5 = fract(((f * 1.60000002384185791015625) + (r * 0.60000002384185791015625)) - (T * 0.02999999932944774627685546875));
    vec3 col = pal(param_5);
    col *= (0.3499999940395355224609375 + (0.89999997615814208984375 * smoothstep(0.3499999940395355224609375, 0.800000011920928955078125, f)));
    col += ((_516.c3.xyz * smoothstep(0.0199999995529651641845703125, 0.0, abs(fract(f * 6.0) - 0.5) - 0.4600000083446502685546875)) * 0.25);
    return mix(_516.c0.xyz, col, vec3(((smoothstep(0.75, 0.0500000007450580596923828125, r) * 0.60000002384185791015625) + 0.4000000059604644775390625) * 0.699999988079071044921875));
}

vec2 plexPt(vec2 id, float T)
{
    vec2 param = id;
    vec2 h = hash2(param);
    return (id + vec2(0.5)) + (vec2(sin((T * (0.300000011920928955078125 + (0.4000000059604644775390625 * h.x))) + (h.y * 6.283185482025146484375)), cos((T * (0.25 + (0.4000000059604644775390625 * h.y))) + (h.x * 6.283185482025146484375))) * 0.4000000059604644775390625);
}

vec3 sPlexus(vec2 q, float T)
{
    vec3 col = mix(_516.c0.xyz, _516.c1.xyz * 0.5, vec3(smoothstep(0.60000002384185791015625, -0.5, q.y)));
    vec2 g = (q * 6.0) + vec2(T * 0.0500000007450580596923828125, 0.0);
    vec2 id = floor(g);
    int n = 0;
    vec2 pts[9];
    for (int j = -1; j <= 1; j++)
    {
        for (int i = -1; i <= 1; i++)
        {
            vec2 param = id + vec2(float(i), float(j));
            float param_1 = T;
            pts[n] = plexPt(param, param_1);
            n++;
        }
    }
    float lines = 0.0;
    int _4013;
    int _4019;
    int _4025;
    int _4039;
    int _4044;
    int _4055;
    int _4061;
    for (int k = 0; k < 12; k++)
    {
        if (k < 8)
        {
            _4013 = 4;
        }
        else
        {
            if (k == 8)
            {
                _4019 = 1;
            }
            else
            {
                if (k == 9)
                {
                    _4025 = 1;
                }
                else
                {
                    _4025 = (k == 10) ? 7 : 7;
                }
                _4019 = _4025;
            }
            _4013 = _4019;
        }
        int a = _4013;
        if (k < 8)
        {
            if (k < 4)
            {
                _4044 = k;
            }
            else
            {
                _4044 = k + 1;
            }
            _4039 = _4044;
        }
        else
        {
            if (k == 8)
            {
                _4055 = 3;
            }
            else
            {
                if (k == 9)
                {
                    _4061 = 5;
                }
                else
                {
                    _4061 = (k == 10) ? 3 : 5;
                }
                _4055 = _4061;
            }
            _4039 = _4055;
        }
        int b = _4039;
        float len = length(pts[a] - pts[b]);
        if (len > 1.35000002384185791015625)
        {
            continue;
        }
        vec2 param_2 = g;
        vec2 param_3 = pts[a];
        vec2 param_4 = pts[b];
        lines += (smoothstep(0.02199999988079071044921875, 0.0, sdSeg(param_2, param_3, param_4)) * smoothstep(1.35000002384185791015625, 0.60000002384185791015625, len));
    }
    for (int i_1 = 0; i_1 < 9; i_1++)
    {
        float pd = length(g - pts[i_1]);
        col += (_516.c3.xyz * ((smoothstep(0.070000000298023223876953125, 0.0, pd) * 0.89999997615814208984375) + (exp((-pd) * 12.0) * 0.119999997317790985107421875)));
    }
    col += ((mix(_516.c2.xyz, _516.c3.xyz, vec3(0.5 + (0.5 * sin((q.x * 2.0) + (T * 0.20000000298023223876953125))))) * min(lines, 1.5)) * 0.449999988079071044921875);
    return col;
}

vec3 sEq(vec2 q, float T, float e, float asp)
{
    vec3 col = mix(_516.c0.xyz, _516.c1.xyz * 0.5, vec3(smoothstep(0.5, -0.5, q.y)));
    float n = 56.0;
    float x = ((q.x / asp) + 0.5) * n;
    float i = floor(x);
    float fx = fract(x);
    vec2 param = vec2(i * 0.3499999940395355224609375, T * 2.2000000476837158203125);
    vec2 param_1 = vec2(i * 0.89999997615814208984375, T * 5.0);
    float lvl = (pow(_noise(param), 1.39999997615814208984375) * 0.800000011920928955078125) + (0.20000000298023223876953125 * _noise(param_1));
    lvl *= (0.550000011920928955078125 + (0.699999988079071044921875 * e));
    float hgt = 0.039999999105930328369140625 + (0.4199999868869781494140625 * lvl);
    float base = -0.300000011920928955078125;
    float bar = step(0.119999997317790985107421875, fx) * step(fx, 0.87999999523162841796875);
    float y = q.y - base;
    float param_2 = clamp(y / 0.5, 0.0, 1.0);
    vec3 bc = pal(param_2);
    if ((y > 0.0) && (y < hgt))
    {
        col = mix(col, bc, vec3(bar * (0.60000002384185791015625 + (0.4000000059604644775390625 * step(0.25, fract(y * 60.0))))));
    }
    vec2 param_3 = vec2(i * 0.3499999940395355224609375, (T - 0.300000011920928955078125) * 2.2000000476837158203125);
    float cap = (hgt + 0.0199999995529651641845703125) + (0.02999999932944774627685546875 * pow(_noise(param_3), 1.39999997615814208984375));
    col = mix(col, _516.c3.xyz, vec3(bar * smoothstep(0.0040000001899898052215576171875, 0.0, abs(y - cap))));
    bool _4289 = y < 0.0;
    bool _4297;
    if (_4289)
    {
        _4297 = (-y) < (hgt * 0.60000002384185791015625);
    }
    else
    {
        _4297 = _4289;
    }
    if (_4297)
    {
        col = mix(col, bc, vec3((bar * 0.180000007152557373046875) * (1.0 + (y / (hgt * 0.60000002384185791015625)))));
    }
    col += ((_516.c2.xyz * 0.07999999821186065673828125) * exp((-abs(y)) * 6.0));
    return col;
}

vec3 planetCol(float i)
{
    if (i < 0.5)
    {
        return vec3(0.62000000476837158203125, 0.550000011920928955078125, 0.5);
    }
    if (i < 1.5)
    {
        return vec3(0.89999997615814208984375, 0.7200000286102294921875, 0.449999988079071044921875);
    }
    if (i < 2.5)
    {
        return vec3(0.300000011920928955078125, 0.550000011920928955078125, 0.949999988079071044921875);
    }
    if (i < 3.5)
    {
        return vec3(0.85000002384185791015625, 0.4199999868869781494140625, 0.2800000011920928955078125);
    }
    if (i < 4.5)
    {
        return vec3(0.85000002384185791015625, 0.699999988079071044921875, 0.519999980926513671875);
    }
    return vec3(0.449999988079071044921875, 0.75, 0.89999997615814208984375);
}

vec3 drawPlanet(inout vec3 col, vec2 q, float i, float T, bool front)
{
    float R = (0.100000001490116119384765625 + (0.07500000298023223876953125 * i)) + ((0.01200000010430812835693359375 * i) * i);
    vec2 param = vec2(i, 2.0);
    float a = ((T * 0.3499999940395355224609375) / pow(R / 0.100000001490116119384765625, 1.5)) + (hash(param) * 6.283185482025146484375);
    float depth = sin(a);
    if ((depth < 0.0) != front)
    {
        return col;
    }
    vec2 pos = vec2(cos(a) * R, (depth * R) * 0.300000011920928955078125);
    float pr = (((0.010999999940395355224609375 + (0.006000000052154064178466796875 * i)) - ((0.0007999999797903001308441162109375 * i) * i)) + (((i > 3.5) && (i < 4.5)) ? 0.008000000379979610443115234375 : 0.0)) * (1.0 - (0.119999997317790985107421875 * depth));
    vec2 lp = (q - pos) / vec2(pr);
    float rl = length(vec2(lp.x, lp.y / 0.319999992847442626953125));
    bool ringed = (i > 3.5) && (i < 4.5);
    float _4450;
    if (ringed)
    {
        _4450 = (smoothstep(1.4500000476837158203125, 1.5499999523162841796875, rl) * smoothstep(2.349999904632568359375, 2.25, rl)) * (0.60000002384185791015625 + (0.4000000059604644775390625 * sin(rl * 22.0)));
    }
    else
    {
        _4450 = 0.0;
    }
    float ring = _4450;
    bool _4477;
    if (ringed)
    {
        _4477 = lp.y > 0.0;
    }
    else
    {
        _4477 = ringed;
    }
    if (_4477)
    {
        col = mix(col, vec3(0.637499988079071044921875, 0.5625, 0.449999988079071044921875), vec3(ring * 0.800000011920928955078125));
    }
    float l2 = dot(lp, lp);
    if (l2 < 1.0)
    {
        vec3 n = vec3(lp, sqrt(1.0 - l2));
        vec3 L = normalize(vec3(-pos, 0.2199999988079071044921875 * length(pos)));
        float dif = max(dot(n, L), 0.0);
        float param_1 = i;
        vec3 pc = planetCol(param_1);
        bool _4524 = i > 4.5;
        bool _4533;
        if (!_4524)
        {
            _4533 = (i > 3.5) && (i < 4.5);
        }
        else
        {
            _4533 = _4524;
        }
        if (_4533)
        {
            pc *= (0.85000002384185791015625 + (0.1500000059604644775390625 * sin((lp.y * 9.0) + i)));
        }
        if ((i > 1.5) && (i < 2.5))
        {
            vec2 param_2 = (lp * 2.5) + vec2(3.0);
            pc = mix(pc, vec3(0.300000011920928955078125, 0.60000002384185791015625, 0.3499999940395355224609375), vec3(smoothstep(0.550000011920928955078125, 0.64999997615814208984375, _noise(param_2))));
        }
        float aa = smoothstep(1.0, 1.0 - ((2.5 * AA) / pr), sqrt(l2));
        col = mix(col, (pc * (0.039999999105930328369140625 + (1.10000002384185791015625 * dif))) + ((_516.c2.xyz * 0.0500000007450580596923828125) * pow(1.0 - n.z, 3.0)), vec3(aa));
    }
    bool _4598;
    if (ringed)
    {
        _4598 = lp.y <= 0.0;
    }
    else
    {
        _4598 = ringed;
    }
    if (_4598)
    {
        col = mix(col, vec3(0.680000007152557373046875, 0.60000002384185791015625, 0.4799999892711639404296875), vec3(ring * 0.85000002384185791015625));
    }
    col += (_516.c3.xyz * 0.0);
    return col;
}

vec3 sOrbits(vec2 q, float T)
{
    vec2 param = q;
    float param_1 = 0.449999988079071044921875;
    vec2 mw = rot(param, param_1);
    vec2 param_2 = (mw * vec2(3.0, 9.0)) + vec2(2.0);
    float _4639 = fbm(param_2);
    float band = exp(((-mw.y) * mw.y) * 16.0) * (0.3499999940395355224609375 + (0.64999997615814208984375 * _4639));
    vec3 col = _516.c0.xyz + ((mix(_516.c1.xyz, _516.c2.xyz, vec3(0.25)) * band) * 0.4000000059604644775390625);
    vec2 param_3 = q + vec2(1.0);
    float param_4 = 90.0;
    float param_5 = T;
    vec2 param_6 = (q * 1.2999999523162841796875) + vec2(7.0);
    float param_7 = 45.0;
    float param_8 = T;
    col += (vec3(1.0) * ((stars(param_3, param_4, param_5) * 0.550000011920928955078125) + ((stars(param_6, param_7, param_8) * 0.5) * band)));
    vec2 u = vec2(q.x, q.y / 0.300000011920928955078125);
    float L = length(u);
    for (int i = 0; i < 6; i++)
    {
        float fi = float(i);
        float R = (0.100000001490116119384765625 + (0.07500000298023223876953125 * fi)) + ((0.01200000010430812835693359375 * fi) * fi);
        float d = abs(L - R) * mix(1.0, 0.300000011920928955078125, abs(u.y) / max(L, 9.9999997473787516355514526367188e-05));
        col += (((_516.c2.xyz * 0.12999999523162841796875) * exp((-d) * 700.0)) * ((q.y > 0.0) ? 0.60000002384185791015625 : 1.0));
    }
    float ba = atan(u.y, u.x) - (T * 0.0199999995529651641845703125);
    vec2 bg = vec2(ba * 70.0, L * 120.0);
    vec2 param_9 = floor(bg);
    float bh = hash(param_9);
    col += (((((_516.c3.xyz * 0.5) * step(0.89999997615814208984375, bh)) * smoothstep(0.3499999940395355224609375, 0.0, length(fract(bg) - vec2(0.5)))) * smoothstep(0.00999999977648258209228515625, 0.0, abs(L - 0.4050000011920928955078125) - 0.02500000037252902984619140625)) * ((q.y > 0.0) ? 0.60000002384185791015625 : 1.0));
    for (int i_1 = 0; i_1 < 6; i_1++)
    {
        vec3 param_10 = col;
        vec2 param_11 = q;
        float param_12 = float(i_1);
        float param_13 = T;
        bool param_14 = false;
        vec3 _4815 = drawPlanet(param_10, param_11, param_12, param_13, param_14);
        col = _4815;
    }
    float r = length(q * vec2(1.0));
    vec2 param_15 = vec2(atan(q.y, q.x) * 3.0, T * 0.300000011920928955078125);
    float _4833 = fbm(param_15);
    float flare = 0.85000002384185791015625 + (0.1500000059604644775390625 * _4833);
    col += (_516.c3.xyz * (((exp((-r) * 9.0) * 0.550000011920928955078125) * flare) + (exp((-r) * 30.0) * 0.60000002384185791015625)));
    col = mix(col, mix(_516.c3.xyz, vec3(1.0), vec3(0.60000002384185791015625)), vec3(smoothstep(0.0419999994337558746337890625 + AA, 0.0419999994337558746337890625 - AA, r)));
    for (int i_2 = 0; i_2 < 6; i_2++)
    {
        vec3 param_16 = col;
        vec2 param_17 = q;
        float param_18 = float(i_2);
        float param_19 = T;
        bool param_20 = true;
        vec3 _4889 = drawPlanet(param_16, param_17, param_18, param_19, param_20);
        col = _4889;
    }
    return col;
}

vec3 sBubbles(vec2 q, float T)
{
    float hx = (_516.size.x / max(_516.size.y, 1.0)) * 0.5;
    vec3 col = mix(_516.c0.xyz, _516.c1.xyz, vec3(smoothstep(-0.699999988079071044921875, 0.699999988079071044921875, q.y) * 0.85000002384185791015625));
    for (int i = 0; i < 10; i++)
    {
        float fi = float(i);
        vec2 param = vec2(fi, 4.19999980926513671875);
        float h = hash(param);
        vec2 bp = vec2(((fract((h * 13.0) + (fi * 0.617999970912933349609375)) - 0.5) * 2.0) * hx, fract(h * 7.0) - 0.5) + (vec2(sin((T * 0.070000000298023223876953125) + fi), cos((T * 0.0500000007450580596923828125) + fi)) * 0.02999999932944774627685546875);
        float r = 0.0500000007450580596923828125 + (0.0900000035762786865234375 * fract(h * 3.0));
        col += ((mix(_516.c2.xyz, _516.c3.xyz, vec3(fract(h * 5.0))) * 0.0350000001490116119384765625) * smoothstep(r, r * 0.800000011920928955078125, length(q - bp)));
    }
    for (int i_1 = 0; i_1 < 14; i_1++)
    {
        float fi_1 = float(i_1);
        vec2 param_1 = vec2(fi_1 * 1.7000000476837158203125, 9.1000003814697265625);
        float h_1 = hash(param_1);
        float z = fract((h_1 * 5.69999980926513671875) + (fi_1 * 0.2899999916553497314453125));
        float R = mix(0.02999999932944774627685546875, 0.12999999523162841796875, z * z);
        float yy = mod((fract(h_1 * 3.2999999523162841796875) * 1.7000000476837158203125) + (T * (0.01200000010430812835693359375 + (0.0199999995529651641845703125 * z))), 1.7000000476837158203125) - 0.85000002384185791015625;
        float xx = (((fract((h_1 * 11.1000003814697265625) + (fi_1 * 0.617999970912933349609375)) - 0.5) * 2.0) * hx) + (0.039999999105930328369140625 * sin(((T * 0.300000011920928955078125) + (fi_1 * 2.0)) + (yy * 3.0)));
        vec2 p = q - vec2(xx, yy);
        if (dot(p, p) > ((R * R) * 1.2000000476837158203125))
        {
            continue;
        }
        float wob = 1.0 + (0.0350000001490116119384765625 * sin((T * 1.7000000476837158203125) + (fi_1 * 3.0)));
        p *= vec2(wob, 1.0 / wob);
        float r_1 = length(p);
        float rr = r_1 / R;
        float inside = smoothstep(R + AA, R - AA, r_1);
        vec2 param_2 = (((p / vec2(R)) * 1.39999997615814208984375) + vec2(T * 0.119999997317790985107421875, (-T) * 0.0900000035762786865234375)) + vec2(fi_1 * 3.0);
        float _5130 = fbm(param_2);
        float th = ((_5130 * 1.60000002384185791015625) + ((rr * rr) * 0.699999988079071044921875)) + (T * 0.02999999932944774627685546875);
        vec3 film = vec3(0.550000011920928955078125) + (cos((vec3(th) + vec3(0.0, 0.3300000131130218505859375, 0.670000016689300537109375)) * 6.283185482025146484375) * 0.449999988079071044921875);
        film = mix(film, _516.c2.xyz, vec3(0.20000000298023223876953125));
        float dim = mix(0.550000011920928955078125, 1.0, z);
        float a = inside * (0.0500000007450580596923828125 + (0.60000002384185791015625 * pow(rr, 5.0)));
        col = mix(col, (film * dim) * 1.2000000476837158203125, vec3(a));
        col += ((((film * 0.3499999940395355224609375) * exp((-abs(rr - 0.98500001430511474609375)) * 60.0)) * inside) * dim);
        vec2 w = (p / vec2(R)) - vec2(-0.36000001430511474609375, 0.4199999868869781494140625);
        col += (((vec3(0.60000002384185791015625) * smoothstep(0.300000011920928955078125, 0.0500000007450580596923828125, length(w * vec2(1.0, 1.7000000476837158203125)))) * inside) * dim);
        col += (((vec3(0.25) * smoothstep(0.119999997317790985107421875, 0.0, length((p / vec2(R)) - vec2(0.4199999868869781494140625, -0.4000000059604644775390625)))) * inside) * dim);
    }
    return col;
}

vec3 sMeteors(vec2 q, float T)
{
    vec3 col = mix(_516.c1.xyz, _516.c0.xyz, vec3(smoothstep(-0.5, 0.5, q.y)));
    vec2 param = q;
    float param_1 = 70.0;
    float param_2 = T;
    vec2 param_3 = q + vec2(2.0);
    float param_4 = 30.0;
    float param_5 = T;
    col += (((vec3(1.0) * stars(param, param_1, param_2)) * 0.800000011920928955078125) + ((vec3(0.800000011920928955078125, 0.89999997615814208984375, 1.0) * stars(param_3, param_4, param_5)) * 0.4000000059604644775390625));
    vec2 dir = vec2(-0.87621593475341796875, -0.481918752193450927734375);
    for (int k = 0; k < 8; k++)
    {
        float fk = float(k);
        float P = 2.2000000476837158203125 + (fk * 0.310000002384185791015625);
        float tt = T + (fk * 0.89999997615814208984375);
        float seed = floor(tt / P) + (fk * 11.0);
        float ph = (tt - (floor(tt / P) * P)) / 0.89999997615814208984375;
        if (ph > 1.0)
        {
            continue;
        }
        vec2 param_6 = vec2(seed, 3.0);
        vec2 h = hash2(param_6);
        vec2 head = vec2((-0.20000000298023223876953125) + (h.x * 1.2000000476837158203125), 0.100000001490116119384765625 + (h.y * 0.4000000059604644775390625)) + ((dir * ph) * 0.699999988079071044921875);
        vec2 rel = q - head;
        float along = dot(rel, -dir);
        float across = abs(dot(rel, vec2(-dir.y, dir.x)));
        float tail = (step(0.0, along) * smoothstep(0.2199999988079071044921875, 0.0, along)) * smoothstep(0.0030000000260770320892333984375, 0.0, across);
        col += (((mix(_516.c3.xyz, vec3(1.0), vec3(0.60000002384185791015625)) * (tail + exp((-length(rel)) * 200.0))) * sin(ph * 3.1415927410125732421875)) * 0.89999997615814208984375);
    }
    vec2 param_7 = vec2(q.x * 20.0, 1.0);
    float g = ((-0.37999999523162841796875) + (0.02999999932944774627685546875 * sin(q.x * 4.0))) + (0.0199999995529651641845703125 * _noise(param_7));
    if (q.y < g)
    {
        col = _516.c0.xyz * 0.4000000059604644775390625;
    }
    return col;
}

vec3 sMeadow(vec2 q, float T)
{
    vec3 col = mix(_516.c3.xyz, _516.c1.xyz, vec3(smoothstep(-0.20000000298023223876953125, 0.5, q.y)));
    vec2 sc = vec2(-0.300000011920928955078125, -0.119999997317790985107421875);
    col += ((_516.c3.xyz * 0.5) * exp((-length(q - sc)) * 4.0));
    col = mix(col, vec3(1.0, 0.89999997615814208984375, 0.699999988079071044921875), vec3(smoothstep(0.061999998986721038818359375, 0.0579999983310699462890625, length(q - sc))));
    for (int b = 0; b < 4; b++)
    {
        float fb = float(b);
        float ph = fract((T * 0.0199999995529651641845703125) + (fb * 0.25));
        vec2 bp = vec2((-1.0) + (ph * 2.2000000476837158203125), (0.1500000059604644775390625 + (0.07999999821186065673828125 * fb)) + (0.0199999995529651641845703125 * sin(T + fb)));
        vec2 r = q - bp;
        float wing = sin((T * 7.0) + fb) * 0.008000000379979610443115234375;
        vec2 param = r;
        vec2 param_1 = vec2(-0.014999999664723873138427734375, wing);
        vec2 param_2 = vec2(0.0);
        vec2 param_3 = r;
        vec2 param_4 = vec2(0.0);
        vec2 param_5 = vec2(0.014999999664723873138427734375, wing);
        float bird = min(sdSeg(param, param_1, param_2), sdSeg(param_3, param_4, param_5));
        col = mix(col, _516.c0.xyz, vec3(smoothstep(0.0024999999441206455230712890625, 0.0, bird)));
    }
    for (int l = 0; l < 4; l++)
    {
        float L = float(l);
        float k = L / 3.0;
        float y0 = (-0.07999999821186065673828125) - (0.119999997317790985107421875 * L);
        float dens = 120.0 + (80.0 * L);
        float xi = floor(q.x * dens);
        for (int j = -1; j <= 1; j++)
        {
            float id = xi + float(j);
            vec2 param_6 = vec2(id, L);
            float h = hash(param_6);
            float bx = (id + 0.5) / dens;
            float hgt = (0.0599999986588954925537109375 + (0.119999997317790985107421875 * h)) * (0.60000002384185791015625 + (0.60000002384185791015625 * k));
            float t = clamp((q.y - y0) / hgt, 0.0, 1.0);
            float gust = 0.5 + (0.5 * sin(((bx * 3.0) - (T * 1.39999997615814208984375)) + L));
            float bend = (((0.00999999977648258209228515625 + (0.0500000007450580596923828125 * gust)) * t) * t) * (0.5 + k);
            float d = abs((q.x - bx) - bend) - ((0.0040000001899898052215576171875 * (1.0 - t)) * (0.699999988079071044921875 + k));
            bool _5636 = q.y > (y0 - 0.20000000298023223876953125);
            bool _5645;
            if (_5636)
            {
                _5645 = q.y < (y0 + hgt);
            }
            else
            {
                _5645 = _5636;
            }
            if (_5645 && (d < 0.0))
            {
                col = mix(_516.c2.xyz * (0.4000000059604644775390625 + (0.5 * t)), _516.c0.xyz, vec3(0.60000002384185791015625 * k)) * (0.5 + (0.5 * (1.0 - k)));
            }
        }
        if (q.y < y0)
        {
            col = mix(_516.c2.xyz * 0.3499999940395355224609375, _516.c0.xyz, vec3(0.5 + (0.4000000059604644775390625 * k)));
        }
    }
    return col;
}

vec3 sHighway(vec2 q, float T)
{
    float hy = 0.0199999995529651641845703125;
    vec3 col = mix(_516.c1.xyz, _516.c0.xyz, vec3(smoothstep(hy, 0.5, q.y)));
    float bx = floor(q.x * 22.0);
    vec2 param = vec2(bx, 1.0);
    float bh = (hy + 0.0500000007450580596923828125) + ((0.180000007152557373046875 * hash(param)) * smoothstep(0.100000001490116119384765625, 0.89999997615814208984375, abs(q.x)));
    bool _5731 = q.y > hy;
    bool _5738;
    if (_5731)
    {
        _5738 = q.y < bh;
    }
    else
    {
        _5738 = _5731;
    }
    if (_5738)
    {
        col = _516.c0.xyz * 0.800000011920928955078125;
        vec2 w = floor(vec2(q.x * 150.0, q.y * 120.0));
        vec2 param_1 = w;
        col += (((vec3(0.4000000059604644775390625, 0.319999992847442626953125, 0.20000000298023223876953125) * step(0.800000011920928955078125, hash(param_1))) * step(0.5, fract(q.x * 150.0))) * step(0.4000000059604644775390625, fract(q.y * 120.0)));
    }
    if (q.y < hy)
    {
        float z = 0.25 / ((hy - q.y) + 0.0040000001899898052215576171875);
        float cx = (0.4000000059604644775390625 * sin((z * 0.07999999821186065673828125) + 1.0)) - 0.336588382720947265625;
        float lat = (q.x - ((cx / z) * 3.0)) * z;
        col = _516.c0.xyz * 0.699999988079071044921875;
        float fog = exp((-(hy - q.y)) * 3.0);
        float _5851;
        for (int i = 0; i < 6; i++)
        {
            float fi = float(i);
            float lane = (fi - 2.5) * 0.3499999940395355224609375;
            float d = abs(lat - lane);
            bool away = i < 3;
            bvec3 _5845 = bvec3(away);
            vec3 lc = vec3(_5845.x ? vec3(1.0, 0.180000007152557373046875, 0.119999997317790985107421875).x : vec3(1.0, 0.920000016689300537109375, 0.75).x, _5845.y ? vec3(1.0, 0.180000007152557373046875, 0.119999997317790985107421875).y : vec3(1.0, 0.920000016689300537109375, 0.75).y, _5845.z ? vec3(1.0, 0.180000007152557373046875, 0.119999997317790985107421875).z : vec3(1.0, 0.920000016689300537109375, 0.75).z);
            if (away)
            {
                _5851 = (-T) * 3.0;
            }
            else
            {
                _5851 = T * 4.0;
            }
            float flow = 0.60000002384185791015625 + (0.4000000059604644775390625 * sin(((z * 0.60000002384185791015625) + _5851) + (fi * 2.0)));
            col += ((((lc * smoothstep(0.0599999986588954925537109375, 0.0, d)) * flow) * 0.699999988079071044921875) * (0.300000011920928955078125 + (0.699999988079071044921875 * fog)));
            col += ((lc * exp((-d) * 5.0)) * 0.0500000007450580596923828125);
        }
        float dash = step(0.5, fract((z * 0.4000000059604644775390625) - (T * 2.0))) * smoothstep(0.02999999932944774627685546875, 0.0, abs(lat));
        col += ((vec3(0.60000002384185791015625) * dash) * 0.25);
    }
    col += ((_516.c3.xyz * 0.25) * exp((-abs(q.y - hy)) * 30.0));
    return col;
}

vec3 sVortex(vec2 q, float T)
{
    float r = length(q) + 9.9999997473787516355514526367188e-05;
    float a = atan(q.y, q.x);
    float u = (((a / 6.283185482025146484375) * 3.0) + (log(r) * 1.35000002384185791015625)) - (T * 0.0599999986588954925537109375);
    float band = 0.5 + (0.5 * cos(u * 6.283185482025146484375));
    band = pow(band, 2.5);
    float u2 = (((a / 6.283185482025146484375) * 5.0) - (log(r) * 0.89999997615814208984375)) + (T * 0.0350000001490116119384765625);
    float fine = pow(0.5 + (0.5 * cos(u2 * 6.283185482025146484375)), 6.0);
    float param = 0.5 + (0.5 * sin(((log(r) * 1.60000002384185791015625) + (0.60000002384185791015625 * sin(a + (T * 0.0500000007450580596923828125)))) - (T * 0.02999999932944774627685546875)));
    vec3 tint = pal(param);
    float fade = smoothstep(0.014999999664723873138427734375, 0.25, r) * exp((-r) * 1.60000002384185791015625);
    vec3 col = _516.c0.xyz;
    col += (((tint * band) * fade) * 1.0499999523162841796875);
    col += (((mix(_516.c3.xyz, vec3(1.0), vec3(0.300000011920928955078125)) * fine) * fade) * 0.3499999940395355224609375);
    col += ((_516.c3.xyz * 0.5) * exp((-r) * 14.0));
    vec2 param_1 = q;
    float param_2 = 55.0;
    float param_3 = T;
    col += (((vec3(1.0) * stars(param_1, param_2, param_3)) * 0.3499999940395355224609375) * (1.0 - fade));
    return col;
}

vec3 sRibbons(vec2 q, float T)
{
    vec3 col = _516.c0.xyz;
    for (int i = 0; i < 4; i++)
    {
        float fi = float(i);
        float y = ((0.180000007152557373046875 * sin(((q.x * (1.60000002384185791015625 + (0.300000011920928955078125 * fi))) + (T * (0.5 + (0.1500000059604644775390625 * fi)))) + (fi * 1.89999997615814208984375))) + (0.0599999986588954925537109375 * sin(((q.x * 4.0) - (T * 0.699999988079071044921875)) + fi))) + ((fi - 1.5) * 0.0599999986588954925537109375);
        float tw = cos(((q.x * (3.0 + fi)) + (T * (0.800000011920928955078125 + (0.20000000298023223876953125 * fi)))) + fi);
        float th = 0.0040000001899898052215576171875 + (0.02999999932944774627685546875 * abs(tw));
        float d = abs(q.y - y);
        float param = fract(((fi * 0.300000011920928955078125) + (q.x * 0.1500000059604644775390625)) + (T * 0.0199999995529651641845703125));
        vec3 rc = pal(param);
        float body = smoothstep(th, th - 0.0030000000260770320892333984375, d);
        col = mix(col, (rc * (0.449999988079071044921875 + (0.550000011920928955078125 * abs(tw)))) + (vec3(0.20000000298023223876953125) * pow(abs(tw), 8.0)), vec3(body * 0.85000002384185791015625));
        col += (((rc * 0.0035000001080334186553955078125) / vec3(d + 0.00999999977648258209228515625)) * 0.25);
    }
    return col;
}

vec3 sGlobe(vec2 q, float T)
{
    vec3 col = _516.c0.xyz + ((_516.c1.xyz * 0.25) * exp((-length(q)) * 3.0));
    float R = 0.3300000131130218505859375;
    vec2 c = q - vec2(0.0);
    float r = length(c);
    col += (((_516.c2.xyz * 0.3499999940395355224609375) * smoothstep(0.0199999995529651641845703125, 0.0, abs(r - R))) + ((_516.c2.xyz * 0.1500000059604644775390625) * exp((-abs(r - R)) * 30.0)));
    if (r < R)
    {
        for (int side = 0; side < 2; side++)
        {
            float z = sqrt((R * R) - (r * r)) * ((side == 0) ? 1.0 : (-1.0));
            vec3 n = vec3(c.x, c.y, z) / vec3(R);
            float tilt = 0.4000000059604644775390625;
            n = vec3(n.x, (n.y * cos(tilt)) - (n.z * sin(tilt)), (n.y * sin(tilt)) + (n.z * cos(tilt)));
            float ang = T * 0.25;
            n = vec3((n.x * cos(ang)) + (n.z * sin(ang)), n.y, ((-n.x) * sin(ang)) + (n.z * cos(ang)));
            float lat = asin(clamp(n.y, -1.0, 1.0));
            float lon = atan(n.x, n.z);
            vec2 g = vec2(lon, lat) / vec2(0.261799395084381103515625);
            vec2 w = fwidth(g);
            vec2 gl = vec2(1.0) - smoothstep(vec2(0.0), w * 1.5, abs(fract(g) - vec2(0.5)) - vec2(0.449999988079071044921875));
            float line = max(gl.x, gl.y);
            vec2 param = vec2(lon * 1.5, lat * 2.0) + vec2(3.0);
            vec2 param_1 = vec2(lon * 4.0, lat * 5.0);
            float land = smoothstep(0.5, 0.560000002384185791015625, (_noise(param) * 0.64999997615814208984375) + (_noise(param_1) * 0.3499999940395355224609375));
            float k = (side == 0) ? 1.0 : 0.300000011920928955078125;
            col += ((((_516.c3.xyz * line) * 0.449999988079071044921875) * k) + (((_516.c2.xyz * land) * 0.300000011920928955078125) * k));
            if (side == 0)
            {
                col += (_516.c2.xyz * 0.07999999821186065673828125);
            }
        }
        col *= (0.85000002384185791015625 + (0.1500000059604644775390625 * step(0.5, fract(((q.y * _516.size.y) / 4.0) + (T * 2.0)))));
    }
    return col;
}

vec3 sDNA(vec2 q, float T)
{
    vec3 col = _516.c0.xyz + ((_516.c1.xyz * 0.20000000298023223876953125) * exp((-abs(q.y)) * 4.0));
    vec2 param = q;
    float param_1 = -0.25;
    vec2 p = rot(param, param_1);
    float ph = (p.x * 9.0) + (T * 0.89999997615814208984375);
    float A = 0.10999999940395355224609375;
    vec3 _6500;
    for (int s = 0; s < 2; s++)
    {
        float o = float(s) * 3.1415927410125732421875;
        float y = A * sin(ph + o);
        float z = cos(ph + o);
        float d = abs(p.y - y);
        float w = 0.008000000379979610443115234375 + (0.006000000052154064178466796875 * ((z * 0.5) + 0.5));
        if (s == 0)
        {
            _6500 = _516.c2.xyz;
        }
        else
        {
            _6500 = _516.c3.xyz;
        }
        vec3 sc = _6500;
        col = mix(col, sc * (0.449999988079071044921875 + (0.550000011920928955078125 * ((z * 0.5) + 0.5))), vec3(smoothstep(w, w - 0.0030000000260770320892333984375, d) * (0.5 + (0.5 * step(0.0, z)))));
        col += (((sc * 0.0040000001899898052215576171875) / vec3(d + 0.008000000379979610443115234375)) * 0.300000011920928955078125);
    }
    float rung = fract(ph / 1.0471975803375244140625);
    float rx = (floor(ph / 1.0471975803375244140625) + 0.5) * 1.0471975803375244140625;
    float xr = (rx - (T * 0.89999997615814208984375)) / 9.0;
    float y1 = A * sin(rx);
    float y2 = A * sin(rx + 3.1415927410125732421875);
    vec2 param_2 = p;
    vec2 param_3 = vec2(xr, y1);
    vec2 param_4 = vec2(xr, y2);
    float dr = sdSeg(param_2, param_3, param_4);
    vec3 rc = mix(_516.c2.xyz, _516.c3.xyz, vec3(smoothstep(y1, y2, p.y)));
    col = mix(col, rc * 0.699999988079071044921875, vec3(smoothstep(0.0040000001899898052215576171875, 0.001000000047497451305389404296875, dr) * 0.800000011920928955078125));
    vec2 param_5 = q + vec2(T * 0.00999999977648258209228515625, 0.0);
    float param_6 = 40.0;
    float param_7 = T;
    col += ((vec3(1.0) * stars(param_5, param_6, param_7)) * 0.300000011920928955078125);
    return col;
}

vec3 auroraSky(vec2 q, float T)
{
    vec3 col = mix(_516.c1.xyz, _516.c0.xyz, vec3(smoothstep(-0.100000001490116119384765625, 0.5, q.y)));
    vec2 param = q + vec2(3.0);
    float param_1 = 70.0;
    float param_2 = T;
    col += (((vec3(1.0) * stars(param, param_1, param_2)) * 0.550000011920928955078125) * smoothstep(-0.0500000007450580596923828125, 0.25, q.y));
    float acc = 0.0;
    vec3 ac = vec3(0.0);
    for (int i = 0; i < 3; i++)
    {
        float fi = float(i);
        float base = (0.039999999105930328369140625 + (0.070000000298023223876953125 * fi)) + (0.0500000007450580596923828125 * sin(((q.x * (1.60000002384185791015625 + (fi * 0.699999988079071044921875))) + (T * (0.070000000298023223876953125 + (0.02999999932944774627685546875 * fi)))) + (fi * 2.0)));
        vec2 param_3 = vec2((q.x * 2.0) + (fi * 7.0), T * 0.0500000007450580596923828125);
        float _6739 = fbm(param_3);
        base += (0.02999999932944774627685546875 * (_6739 - 0.5));
        float d = q.y - base;
        vec2 param_4 = vec2((q.x * 24.0) + (fi * 13.0), (T * 0.25) + fi);
        float _6762 = fbm(param_4);
        float rays = 0.550000011920928955078125 + (0.449999988079071044921875 * _6762);
        float curtain = (((smoothstep(-0.0599999986588954925537109375, 0.01200000010430812835693359375, d) * smoothstep(-0.0599999986588954925537109375, 0.0, d)) * exp((-max(d, 0.0)) * (7.0 - (fi * 1.5)))) * rays) * rays;
        vec3 cc = mix(_516.c2.xyz, _516.c3.xyz, vec3(clamp((d * 5.0) + (fi * 0.300000011920928955078125), 0.0, 1.0)));
        ac += ((cc * curtain) * (0.85000002384185791015625 - (0.20000000298023223876953125 * fi)));
        acc += curtain;
    }
    col += (ac * 0.89999997615814208984375);
    return col;
}

float ridge(float x, float s, float h, float a)
{
    float v = 0.0;
    float amp = 0.550000011920928955078125;
    float f = 1.60000002384185791015625;
    for (int i = 0; i < 4; i++)
    {
        vec2 param = vec2((x * f) + s, s * 1.7000000476837158203125);
        v += (amp * (1.0 - abs((_noise(param) * 2.0) - 1.0)));
        f *= 2.099999904632568359375;
        amp *= 0.449999988079071044921875;
    }
    return h + (a * (v - 0.550000011920928955078125));
}

vec3 sAuroraLake(vec2 q, float T)
{
    float hz = -0.23999999463558197021484375;
    vec3 farc = mix(_516.c0.xyz, _516.c1.xyz, vec3(0.550000011920928955078125));
    vec3 col;
    if (q.y > hz)
    {
        vec2 param = q;
        float param_1 = T;
        col = auroraSky(param, param_1);
        float param_2 = q.x;
        float param_3 = 1.2999999523162841796875;
        float param_4 = -0.07999999821186065673828125;
        float param_5 = 0.20000000298023223876953125;
        float far = ridge(param_2, param_3, param_4, param_5);
        float param_6 = (q.x * 1.2999999523162841796875) + 4.0;
        float param_7 = 7.099999904632568359375;
        float param_8 = -0.17000000178813934326171875;
        float param_9 = 0.119999997317790985107421875;
        float near = ridge(param_6, param_7, param_8, param_9);
        col = mix(col, farc + ((_516.c2.xyz * 0.0500000007450580596923828125) * smoothstep(far - 0.119999997317790985107421875, far, q.y)), vec3(smoothstep(far + AA, far - AA, q.y)));
        col = mix(col, _516.c0.xyz * 0.550000011920928955078125, vec3(smoothstep(near + AA, near - AA, q.y)));
    }
    else
    {
        float d = hz - q.y;
        vec2 m = vec2(q.x + ((0.0040000001899898052215576171875 * sin((q.y * 180.0) + (T * 1.2000000476837158203125))) * (0.300000011920928955078125 + (d * 3.0))), (2.0 * hz) - q.y);
        vec2 param_10 = m;
        float param_11 = T;
        vec3 refl = auroraSky(param_10, param_11);
        float param_12 = m.x;
        float param_13 = 1.2999999523162841796875;
        float param_14 = -0.07999999821186065673828125;
        float param_15 = 0.20000000298023223876953125;
        float far_1 = ridge(param_12, param_13, param_14, param_15);
        float param_16 = (m.x * 1.2999999523162841796875) + 4.0;
        float param_17 = 7.099999904632568359375;
        float param_18 = -0.17000000178813934326171875;
        float param_19 = 0.119999997317790985107421875;
        float near_1 = ridge(param_16, param_17, param_18, param_19);
        if (m.y < far_1)
        {
            refl = farc;
        }
        if (m.y < near_1)
        {
            refl = _516.c0.xyz * 0.550000011920928955078125;
        }
        col = (refl * (0.550000011920928955078125 - (0.5 * d))) + (_516.c0.xyz * 0.300000011920928955078125);
        col += (vec3(0.048000000417232513427734375, 0.0540000014007091522216796875, 0.0599999986588954925537109375) * smoothstep(0.0040000001899898052215576171875, 0.0, abs((q.y - hz) + 0.00200000009499490261077880859375)));
    }
    return col;
}

float chromeH(vec2 p, float T)
{
    vec2 w = p + (vec2(sin((p.y * 2.2999999523162841796875) + (T * 0.20999999344348907470703125)), cos((p.x * 1.89999997615814208984375) - (T * 0.17000000178813934326171875))) * 0.3499999940395355224609375);
    w += (vec2(sin((w.y * 4.099999904632568359375) - (T * 0.12999999523162841796875)), cos((w.x * 3.7000000476837158203125) + (T * 0.189999997615814208984375))) * 0.180000007152557373046875);
    return (sin((w.x * 3.0) + sin(w.y * 2.0)) * 0.5) + (sin(((w.y * 2.599999904632568359375) - (w.x * 1.2999999523162841796875)) + (T * 0.100000001490116119384765625)) * 0.5);
}

vec3 sChrome(vec2 q, float T)
{
    vec2 p = q * 2.2000000476837158203125;
    float e = 0.0040000001899898052215576171875;
    vec2 param = p;
    float param_1 = T;
    float h = chromeH(param, param_1);
    vec2 param_2 = p + vec2(e, 0.0);
    float param_3 = T;
    vec2 param_4 = p + vec2(0.0, e);
    float param_5 = T;
    vec2 g = vec2(chromeH(param_2, param_3) - h, chromeH(param_4, param_5) - h) / vec2(e);
    vec3 n = normalize(vec3((-g) * 0.3499999940395355224609375, 1.0));
    vec3 l = vec3(-0.3980148732662200927734375, 0.5970222949981689453125, 0.696526050567626953125);
    float dif = clamp(dot(n, l), 0.0, 1.0);
    float spec = pow(clamp(dot(reflect(-l, n), vec3(0.0, 0.0, 1.0)), 0.0, 1.0), 24.0);
    float fres = pow(1.0 - n.z, 2.0);
    float param_6 = clamp(0.5 + (0.5 * h), 0.0, 1.0);
    vec3 base = pal(param_6);
    vec3 col = mix(_516.c0.xyz, base, vec3(0.25 + (0.60000002384185791015625 * dif)));
    col += ((mix(_516.c3.xyz, vec3(1.0), vec3(0.60000002384185791015625)) * spec) * 0.550000011920928955078125);
    col += ((_516.c2.xyz * fres) * 0.3499999940395355224609375);
    return col;
}

float bldg(float x, float layer, inout float id)
{
    float w = 0.0500000007450580596923828125 + (0.02999999932944774627685546875 * layer);
    id = floor(x / w);
    vec2 param = vec2(id, layer * 7.0);
    float hgt = 0.100000001490116119384765625 + ((0.319999992847442626953125 * hash(param)) * (1.0 - (0.300000011920928955078125 * layer)));
    return (hgt - 0.119999997317790985107421875) - (0.100000001490116119384765625 * layer);
}

vec3 cityLayer(vec2 q, float T, float layer, inout vec3 col)
{
    float x = ((q.x * (1.0 + (0.300000011920928955078125 * layer))) + (layer * 3.7000000476837158203125)) + ((T * 0.0030000000260770320892333984375) * (2.0 - layer));
    float param = x;
    float param_1 = layer;
    float param_2;
    float _7216 = bldg(param, param_1, param_2);
    float id = param_2;
    float top = _7216;
    if (q.y < top)
    {
        float k = layer / 2.0;
        vec3 wall = mix(_516.c0.xyz * 1.39999997615814208984375, _516.c1.xyz * 0.60000002384185791015625, vec3(1.0 - k)) * (0.60000002384185791015625 + (0.4000000059604644775390625 * k));
        col = wall;
        float w = 0.0500000007450580596923828125 + (0.02999999932944774627685546875 * layer);
        vec2 cell = vec2(fract(x / w) * 6.0, (top - q.y) * (70.0 - (15.0 * layer)));
        vec2 ci = floor(cell);
        vec2 param_3 = ci + vec2(id);
        vec2 param_4 = ((ci + vec2(id * 13.0)) + vec2(layer * 31.0)) + vec2(floor((T * 0.0199999995529651641845703125) + (hash(param_3) * 9.0)));
        float lit = step(0.62000000476837158203125, hash(param_4));
        float inwin = (((((step(0.25, fract(cell.x)) * step(fract(cell.x), 0.800000011920928955078125)) * step(0.300000011920928955078125, fract(cell.y))) * step(fract(cell.y), 0.800000011920928955078125)) * step(1.0, ci.y)) * step(ci.x, 4.5)) * step(0.5, ci.x);
        vec2 param_5 = ci + vec2(id);
        vec3 _7335;
        if (hash(param_5) > 0.699999988079071044921875)
        {
            _7335 = _516.c3.xyz;
        }
        else
        {
            _7335 = vec3(1.0, 0.819999992847442626953125, 0.550000011920928955078125);
        }
        vec3 wc = _7335;
        col += (((wc * lit) * inwin) * (0.550000011920928955078125 - (0.1500000059604644775390625 * k)));
        vec2 param_6 = vec2(id, layer + 4.0);
        float _sign = step(0.800000011920928955078125, hash(param_6));
        float sy = top + 0.01200000010430812835693359375;
        vec2 param_7 = vec2(id, 2.0);
        col += (((mix(_516.c2.xyz, _516.c3.xyz, vec3(hash(param_7))) * _sign) * exp((-abs((q.y - top) + 0.02999999932944774627685546875)) * 60.0)) * 0.25);
    }
    else
    {
        if (layer > 1.5)
        {
            col += ((mix(_516.c2.xyz, _516.c3.xyz, vec3(0.5)) * 0.039999999105930328369140625) * exp((-(q.y - top)) * 8.0));
        }
    }
    return col;
}

vec3 citySky(vec2 q, float T)
{
    vec3 col = mix(_516.c1.xyz * 0.89999997615814208984375, _516.c0.xyz, vec3(smoothstep(-0.20000000298023223876953125, 0.5, q.y)));
    col += ((_516.c2.xyz * 0.180000007152557373046875) * exp((-(q.y + 0.100000001490116119384765625)) * 4.0));
    for (int i = 0; i < 3; i++)
    {
        vec2 param = q;
        float param_1 = T;
        float param_2 = float(i);
        vec3 param_3 = col;
        vec3 _7463 = cityLayer(param, param_1, param_2, param_3);
        col = _7463;
    }
    return col;
}

vec3 sNeonCity(vec2 q, float T)
{
    float st = -0.2700000107288360595703125;
    vec3 col;
    if (q.y > st)
    {
        vec2 param = q;
        float param_1 = T;
        col = citySky(param, param_1);
    }
    else
    {
        float d = st - q.y;
        vec2 param_2 = vec2(q.x * 40.0, (q.y * 400.0) - T);
        vec2 m = vec2((q.x + (0.006000000052154064178466796875 * sin((q.y * 140.0) + (T * 2.0)))) + (0.0040000001899898052215576171875 * _noise(param_2)), ((2.0 * st) - q.y) + ((d * d) * 0.60000002384185791015625));
        vec2 param_3 = m;
        float param_4 = T;
        col = (citySky(param_3, param_4) * (0.449999988079071044921875 - (d * 0.60000002384185791015625))) + (_516.c0.xyz * 0.4000000059604644775390625);
    }
    vec2 rp = vec2((q.x * 90.0) + (q.y * 12.0), (q.y * 6.0) + (T * 3.5));
    vec2 param_5 = vec2(floor(rp.x), 3.0);
    float rid = hash(param_5);
    float streak = (smoothstep(0.07999999821186065673828125, 0.0, abs(fract(rp.x) - 0.5)) * step(0.85000002384185791015625, fract(rp.y + (rid * 7.0)))) * step(0.550000011920928955078125, rid);
    col += ((vec3(0.75, 0.85000002384185791015625, 1.0) * streak) * 0.119999997317790985107421875);
    return col;
}

vec3 sPlanet(vec2 q, float T)
{
    vec2 param = q;
    float param_1 = 80.0;
    float param_2 = T;
    vec2 param_3 = (q * 2.0) + vec2(3.0);
    float _7610 = fbm(param_3);
    vec3 col = (_516.c0.xyz + ((vec3(1.0) * stars(param, param_1, param_2)) * 0.60000002384185791015625)) + ((_516.c1.xyz * 0.1500000059604644775390625) * _7610);
    vec2 pc = vec2(0.119999997317790985107421875, -0.039999999105930328369140625);
    float R = 0.23999999463558197021484375;
    vec2 p = q - pc;
    vec3 lightDir = vec3(-0.744437515735626220703125, 0.446662485599517822265625, 0.4962916672229766845703125);
    vec2 param_4 = p;
    float param_5 = 0.319999992847442626953125;
    vec2 rp = rot(param_4, param_5);
    float rr = length(vec2(rp.x, rp.y / 0.2199999988079071044921875));
    float ringBand = smoothstep(R * 1.32000005245208740234375, R * 1.36000001430511474609375, rr) * smoothstep(R * 2.25, R * 2.2000000476837158203125, rr);
    float gaps = 0.550000011920928955078125 + ((0.449999988079071044921875 * sin(rr * 150.0)) * sin((rr * 61.0) + 1.0));
    gaps *= (1.0 - ((0.85000002384185791015625 * smoothstep(R * 1.83000004291534423828125, R * 1.86000001430511474609375, rr)) * smoothstep(R * 1.92999994754791259765625, R * 1.89999997615814208984375, rr)));
    vec3 ringc = (mix(_516.c2.xyz, _516.c3.xyz, vec3(smoothstep(R * 1.39999997615814208984375, R * 2.2000000476837158203125, rr))) * gaps) * ringBand;
    bool front = rp.y < 0.0;
    float dp = length(p);
    vec2 L2 = normalize(lightDir.xy);
    float along = dot(p, L2);
    float perp = abs((p.x * L2.y) - (p.y * L2.x));
    float pshadow = 1.0 - ((0.920000016689300537109375 * smoothstep(0.0199999995529651641845703125, -0.0199999995529651641845703125, along)) * smoothstep(R * 1.019999980926513671875, R * 0.89999997615814208984375, perp));
    ringc *= pshadow;
    if (!front)
    {
        col = mix(col, ringc * 0.89999997615814208984375, vec3(ringBand * 0.85000002384185791015625));
    }
    if (dp < R)
    {
        vec3 n = vec3(p / vec2(R), sqrt(max(0.0, 1.0 - (dot(p, p) / (R * R)))));
        vec2 param_6 = p;
        float param_7 = 0.319999992847442626953125;
        float lat = rot(param_6, param_7).y / R;
        vec2 param_8 = vec2(lat * 7.0, T * 0.00999999977648258209228515625);
        float _7799 = fbm(param_8);
        vec2 param_9 = vec2((n.x * 3.0) + (T * 0.0199999995529651641845703125), lat * 4.0);
        float _7813 = fbm(param_9);
        float bands = (_7799 * 0.60000002384185791015625) + (0.4000000059604644775390625 * sin((lat * 18.0) + (_7813 * 3.0)));
        vec3 surf = mix(_516.c2.xyz, _516.c3.xyz, vec3(0.5 + (0.5 * bands)));
        float dif = clamp(dot(n, lightDir), 0.0, 1.0);
        vec2 param_10 = p;
        float param_11 = 0.319999992847442626953125;
        float sh = 1.0 - ((0.5 * smoothstep(0.02199999988079071044921875, 0.0, abs(rot(param_10, param_11).y + 0.0350000001490116119384765625))) * smoothstep(-0.20000000298023223876953125, 0.20000000298023223876953125, dif));
        vec3 pcol = (surf * (0.039999999105930328369140625 + (1.0499999523162841796875 * pow(dif, 0.800000011920928955078125)))) * sh;
        pcol += (((_516.c3.xyz * 0.25) * pow(1.0 - n.z, 3.0)) * dif);
        col = mix(col, pcol, vec3(smoothstep(R, R - (AA * 1.5), dp)));
    }
    col += ((((_516.c3.xyz * 0.119999997317790985107421875) * exp((-max(dp - R, 0.0)) * 30.0)) * step(R, dp)) * clamp(dot(normalize(vec3(p, 0.0)), lightDir) + 0.300000011920928955078125, 0.0, 1.0));
    if (front && (ringBand > 0.0))
    {
        col = mix(col, ringc, vec3(ringBand * 0.89999997615814208984375));
    }
    return col;
}

vec3 sLayers(vec2 q, float T)
{
    vec3 col = mix(_516.c0.xyz, mix(_516.c1.xyz, _516.c0.xyz, vec3(0.4000000059604644775390625)), vec3(smoothstep(0.5, -0.5, q.y)));
    col += ((_516.c3.xyz * 0.119999997317790985107421875) * exp((-length(q - vec2(-0.300000011920928955078125, 0.3499999940395355224609375))) * 2.5));
    for (int i = 0; i < 7; i++)
    {
        float fi = float(i);
        float k = fi / 6.0;
        float y0 = 0.2800000011920928955078125 - (k * 0.62000000476837158203125);
        float wv = (y0 + (0.070000000298023223876953125 * sin(((q.x * (1.60000002384185791015625 + (0.4000000059604644775390625 * fi))) + (T * (0.07999999821186065673828125 + (0.0199999995529651641845703125 * fi)))) + (fi * 1.89999997615814208984375)))) + (0.0350000001490116119384765625 * sin(((q.x * (3.2999999523162841796875 - (0.20000000298023223876953125 * fi))) - (T * (0.0599999986588954925537109375 + (0.014999999664723873138427734375 * fi)))) + (fi * 0.699999988079071044921875)));
        float d = q.y - wv;
        if (d < 0.0)
        {
            float param = clamp(0.1500000059604644775390625 + (k * 0.85000002384185791015625), 0.0, 1.0);
            vec3 lc = pal(param);
            lc = mix(lc, _516.c0.xyz, vec3(0.1500000059604644775390625 + ((0.550000011920928955078125 * (1.0 - k)) * 0.60000002384185791015625)));
            float rim = exp(d * 90.0);
            float shade = 0.75 + (0.25 * exp(d * 6.0));
            col = (lc * shade) + ((mix(_516.c3.xyz, vec3(1.0), vec3(0.4000000059604644775390625)) * rim) * (0.180000007152557373046875 + (0.119999997317790985107421875 * k)));
        }
        else
        {
            col *= (1.0 - ((0.25 * exp((-d) * 30.0)) * step(0.5, fi)));
        }
    }
    return col;
}

vec3 sDeep(vec2 q, float T)
{
    float hx = (_516.size.x / max(_516.size.y, 1.0)) * 0.5;
    vec3 col = mix(_516.c0.xyz, _516.c1.xyz * 0.60000002384185791015625, vec3(smoothstep(-0.5, 0.64999997615814208984375, q.y)));
    vec2 lp = q - vec2(-0.25, 0.949999988079071044921875);
    vec2 ld = lp / vec2(max(length(lp), 0.001000000047497451305389404296875));
    vec2 param = vec2(ld.x * 14.0, T * 0.070000000298023223876953125);
    vec2 param_1 = vec2((ld.x * 37.0) + 4.0, (T * 0.0500000007450580596923828125) + 3.0);
    float sh = _noise(param) * _noise(param_1);
    col += (((mix(_516.c2.xyz, _516.c1.xyz, vec3(0.4000000059604644775390625)) * sh) * 0.550000011920928955078125) * smoothstep(-0.449999988079071044921875, 0.5, q.y));
    vec2 param_2 = q + vec2(T * 0.004999999888241291046142578125, T * 0.010999999940395355224609375);
    float param_3 = 26.0;
    float param_4 = T * 0.5;
    col += ((_516.c3.xyz * 0.300000011920928955078125) * stars(param_2, param_3, param_4));
    vec2 param_5 = (q * 1.7000000476837158203125) + vec2((-T) * 0.0040000001899898052215576171875, T * 0.017999999225139617919921875);
    float param_6 = 30.0;
    float param_7 = T * 0.4000000059604644775390625;
    col += ((_516.c2.xyz * 0.180000007152557373046875) * stars(param_5, param_6, param_7));
    for (int i = 0; i < 9; i++)
    {
        float fi = float(i);
        vec2 param_8 = vec2((fi * 3.7000000476837158203125) + 1.0, 7.30000019073486328125);
        float h = hash(param_8);
        float z = fract((h * 7.69999980926513671875) + (fi * 0.37000000476837158203125));
        float sc = mix(0.04500000178813934326171875, 0.13500000536441802978515625, z);
        float yy = mod(((h * 3.0) + (fi * 0.189999997615814208984375)) + (T * (0.00999999977648258209228515625 + (0.01600000075995922088623046875 * z))), 1.5499999523162841796875) - 0.62000000476837158203125;
        float xx = (((fract((h * 13.1000003814697265625) + (fi * 0.617999970912933349609375)) - 0.5) * 1.7999999523162841796875) * hx) + (0.02999999932944774627685546875 * sin((T * 0.20000000298023223876953125) + (fi * 2.0)));
        vec2 p = (q - vec2(xx, yy)) / vec2(sc);
        bool _8274 = abs(p.x) > 2.2000000476837158203125;
        bool _8281;
        if (!_8274)
        {
            _8281 = p.y > 1.5;
        }
        else
        {
            _8281 = _8274;
        }
        bool _8289;
        if (!_8281)
        {
            _8289 = p.y < (-3.7999999523162841796875);
        }
        else
        {
            _8289 = _8281;
        }
        if (_8289)
        {
            continue;
        }
        float ph = (T * 1.2000000476837158203125) + (h * 20.0);
        p.x *= (1.0 + (0.12999999523162841796875 * sin(ph)));
        p.y -= (0.07999999821186065673828125 * cos(ph));
        float r = length(vec2(p.x, p.y * 1.25));
        float hem = smoothstep((-0.23999999463558197021484375) - (0.0500000007450580596923828125 * cos(p.x * 13.0)), -0.119999997317790985107421875, p.y);
        float dome = smoothstep(1.0, 0.920000016689300537109375, r) * hem;
        float rim = exp((-abs(r - 0.959999978542327880859375)) * 9.0) * hem;
        float body = dome * (0.2199999988079071044921875 + ((0.550000011920928955078125 * r) * r));
        body += ((dome * 0.1599999964237213134765625) * pow(abs(sin(atan(p.x, p.y + 0.449999988079071044921875) * 7.0)), 6.0));
        float tent = 0.0;
        for (int k = 0; k < 5; k++)
        {
            float fk = float(k) - 2.0;
            vec2 param_9 = vec2(fi, fk + 5.0);
            float len = 2.099999904632568359375 + (1.10000002384185791015625 * hash(param_9));
            float dy = (-p.y) - 0.14000000059604644775390625;
            if ((dy > 0.0) && (dy < len))
            {
                float wx = (fk * 0.3300000131130218505859375) + ((0.10999999940395355224609375 * sin(((dy * 3.2000000476837158203125) - ph) + (fk * 1.7000000476837158203125))) * dy);
                tent += (exp((-abs(p.x - wx)) * 15.0) * (1.0 - (dy / len)));
            }
        }
        vec3 jc = mix(_516.c2.xyz, _516.c3.xyz, vec3(fract(h * 5.30000019073486328125)));
        float dim = mix(0.5, 1.0, z);
        col += (((jc * ((body + (rim * 0.60000002384185791015625)) + (tent * 0.4000000059604644775390625))) * dim) * 1.14999997615814208984375);
        col += (((jc * 0.0900000035762786865234375) * dim) * exp((-length(p)) * 1.10000002384185791015625));
    }
    return col;
}

vec3 sEclipse(vec2 q, float T)
{
    vec2 p = q - vec2(0.0, 0.070000000298023223876953125);
    float r = length(p);
    vec2 dir = p / vec2(max(r, 9.9999997473787516355514526367188e-05));
    float R = 0.1550000011920928955078125;
    vec2 param = (q * 1.60000002384185791015625) + vec2(5.0);
    float _8511 = fbm(param);
    vec3 col = _516.c0.xyz + (((_516.c1.xyz * 0.2199999988079071044921875) * _8511) * smoothstep(0.89999997615814208984375, 0.100000001490116119384765625, r));
    vec2 param_1 = q + vec2(2.0);
    float param_2 = 60.0;
    float param_3 = T;
    col += (((vec3(1.0) * stars(param_1, param_2, param_3)) * 0.5) * smoothstep(R * 1.60000002384185791015625, R * 4.0, r));
    vec2 param_4 = ((dir * 2.2000000476837158203125) + vec2(T * 0.0199999995529651641845703125, 0.0)) + vec2(3.0);
    float _8546 = fbm(param_4);
    float s1 = _8546;
    vec2 param_5 = ((dir * 7.0) - vec2(0.0, T * 0.02999999932944774627685546875)) + vec2(s1 * 2.0);
    float _8559 = fbm(param_5);
    float s2 = _8559;
    float fall = R / max(r, R);
    float cor = pow(fall, 2.400000095367431640625 - (1.5 * s1)) * (0.449999988079071044921875 + ((1.0 * s2) * s2));
    col += ((mix(_516.c2.xyz, _516.c3.xyz, vec3(pow(fall, 3.0))) * cor) * 0.949999988079071044921875);
    col += ((_516.c3.xyz * 1.10000002384185791015625) * exp((-max(r - R, 0.0)) * 55.0));
    float ba = 0.89999997615814208984375 + (T * 0.0199999995529651641845703125);
    float bd = length(p - (vec2(cos(ba), sin(ba)) * R));
    col += ((vec3(0.89999997615814208984375) * exp((-bd) * 150.0)) + ((_516.c3.xyz * 0.300000011920928955078125) * exp((-bd) * 16.0)));
    vec2 param_6 = (p * 22.0) + vec2(9.0);
    float _8654 = fbm(param_6);
    vec3 moon = (_516.c0.xyz * 0.3499999940395355224609375) + ((_516.c1.xyz * 0.0500000007450580596923828125) * _8654);
    col = mix(col, moon, vec3(smoothstep(R + AA, R - AA, r)));
    return col;
}

vec3 lanternSky(vec2 q, float T, float hz)
{
    vec3 col = mix(mix(_516.c1.xyz, _516.c2.xyz, vec3(0.100000001490116119384765625)), _516.c0.xyz, vec3(smoothstep(hz, 0.60000002384185791015625, q.y)));
    vec2 param = q + vec2(1.0);
    float param_1 = 64.0;
    float param_2 = T;
    col += (((vec3(1.0) * stars(param, param_1, param_2)) * 0.449999988079071044921875) * smoothstep(hz + 0.100000001490116119384765625, 0.4000000059604644775390625, q.y));
    float hx = (_516.size.x / max(_516.size.y, 1.0)) * 0.5;
    for (int i = 0; i < 22; i++)
    {
        float fi = float(i);
        vec2 param_3 = vec2((fi * 2.2999999523162841796875) + 0.699999988079071044921875, 3.099999904632568359375);
        float h = hash(param_3);
        float z = fract((h * 9.1000003814697265625) + (fi * 0.4099999964237213134765625));
        float sc = mix(0.010999999940395355224609375, 0.0460000000894069671630859375, z * z);
        float yy = (hz + 0.0199999995529651641845703125) + (mod(((h * 2.0) + (fi * 0.2700000107288360595703125)) + (T * (0.004999999888241291046142578125 + (0.010999999940395355224609375 * z))), 1.0) * 0.800000011920928955078125);
        float xx = (((fract((h * 17.299999237060546875) + (fi * 0.617999970912933349609375)) - 0.5) * 2.099999904632568359375) * hx) + (0.02500000037252902984619140625 * sin((T * 0.1599999964237213134765625) + (fi * 1.2999999523162841796875)));
        vec2 p = (q - vec2(xx, yy)) / vec2(sc);
        if (dot(p, p) > 200.0)
        {
            continue;
        }
        vec2 param_4 = p;
        float param_5 = 0.07999999821186065673828125 * sin((T * 0.5) + fi);
        p = rot(param_4, param_5);
        float d = max(abs(p.x) - (0.63999998569488525390625 + (0.12999999523162841796875 * p.y)), abs(p.y) - 1.0);
        float body = smoothstep(0.0900000035762786865234375, -0.0900000035762786865234375, d);
        float fl = 0.86000001430511474609375 + ((0.14000000059604644775390625 * sin((T * 3.0) + (h * 40.0))) * sin((T * 1.7000000476837158203125) + (h * 9.0)));
        vec3 lc = mix(_516.c3.xyz, _516.c2.xyz, vec3(clamp(0.5 + (p.y * 0.550000011920928955078125), 0.0, 1.0)));
        float lit = 0.5 + (0.60000002384185791015625 * exp((-length(p - vec2(0.0, -0.800000011920928955078125))) * 1.39999997615814208984375));
        float dim = mix(0.449999988079071044921875, 1.0, z);
        col += ((((lc * body) * lit) * fl) * dim);
        col += ((((_516.c2.xyz * 0.3400000035762786865234375) * exp((-length(p)) * 0.4199999868869781494140625)) * fl) * dim);
    }
    return col;
}

vec3 sLanterns(vec2 q, float T)
{
    float hz = -0.20000000298023223876953125;
    vec3 col;
    if (q.y > hz)
    {
        vec2 param = q;
        float param_1 = T;
        float param_2 = hz;
        col = lanternSky(param, param_1, param_2);
        float param_3 = (q.x * 0.699999988079071044921875) + 2.0;
        float param_4 = 4.19999980926513671875;
        float param_5 = hz + 0.0350000001490116119384765625;
        float param_6 = 0.070000000298023223876953125;
        float hill = ridge(param_3, param_4, param_5, param_6);
        col = mix(col, _516.c0.xyz * 0.5, vec3(smoothstep(hill + AA, hill - AA, q.y)));
    }
    else
    {
        float d = hz - q.y;
        vec2 m = vec2(q.x + ((0.004999999888241291046142578125 * sin((q.y * 170.0) + (T * 1.2999999523162841796875))) * (0.300000011920928955078125 + (d * 4.0))), (2.0 * hz) - q.y);
        vec2 param_7 = m;
        float param_8 = T;
        float param_9 = hz;
        vec3 refl = lanternSky(param_7, param_8, param_9);
        float param_10 = (m.x * 0.699999988079071044921875) + 2.0;
        float param_11 = 4.19999980926513671875;
        float param_12 = hz + 0.0350000001490116119384765625;
        float param_13 = 0.070000000298023223876953125;
        float hill_1 = ridge(param_10, param_11, param_12, param_13);
        if (m.y < hill_1)
        {
            refl = _516.c0.xyz * 0.5;
        }
        col = (refl * (0.7799999713897705078125 - (0.800000011920928955078125 * d))) + (_516.c0.xyz * 0.20000000298023223876953125);
        col += ((_516.c3.xyz * 0.0500000007450580596923828125) * smoothstep(0.0040000001899898052215576171875, 0.0, abs(d - 0.00200000009499490261077880859375)));
    }
    return col;
}

float petals(vec2 q, float T, float sc, float seed)
{
    vec2 g = (q * sc) + vec2((T * 0.1599999964237213134765625) + seed, T * 0.300000011920928955078125);
    g.x += (0.3499999940395355224609375 * sin((g.y * 0.89999997615814208984375) + seed));
    vec2 id = floor(g);
    vec2 f = fract(g) - vec2(0.5);
    vec2 param = id + vec2(seed);
    float h = hash(param);
    if (h < 0.62000000476837158203125)
    {
        return 0.0;
    }
    vec2 param_1 = id + vec2(seed * 3.099999904632568359375);
    vec2 o = (hash2(param_1) - vec2(0.5)) * 0.5;
    float a = (h * 40.0) + (T * (0.60000002384185791015625 + (1.39999997615814208984375 * fract(h * 7.0))));
    vec2 param_2 = f - o;
    float param_3 = a;
    vec2 p = rot(param_2, param_3);
    p.y *= (1.5 + (1.10000002384185791015625 * (0.5 + (0.5 * sin(a * 1.7000000476837158203125)))));
    float d = length(p) - 0.085000000894069671630859375;
    d = max(d, 0.02999999932944774627685546875 - length(p - vec2(0.097999997437000274658203125, 0.0)));
    float e = (AA * sc) * 1.5;
    return smoothstep(e, -e, d);
}

vec3 sSakura(vec2 q, float T)
{
    float hx = (_516.size.x / max(_516.size.y, 1.0)) * 0.5;
    vec3 col = mix(_516.c1.xyz, _516.c0.xyz, vec3(smoothstep(-0.5, 0.5, q.y)));
    vec2 param = q + vec2(4.0);
    float param_1 = 60.0;
    float param_2 = T;
    col += (((vec3(1.0) * stars(param, param_1, param_2)) * 0.3499999940395355224609375) * smoothstep(-0.100000001490116119384765625, 0.4000000059604644775390625, q.y));
    vec2 mp = q - vec2(hx * 0.519999980926513671875, 0.17000000178813934326171875);
    float mr = length(mp);
    float MR = 0.13500000536441802978515625;
    col += (((_516.c3.xyz * 0.2199999988079071044921875) * exp((-max(mr - MR, 0.0)) * 5.0)) + ((_516.c2.xyz * 0.100000001490116119384765625) * exp((-max(mr - MR, 0.0)) * 1.7999999523162841796875)));
    vec2 param_3 = (mp * 9.0) + vec2(2.0);
    float _9231 = fbm(param_3);
    vec3 moon = mix(_516.c3.xyz, vec3(1.0), vec3(0.3499999940395355224609375)) * (0.7799999713897705078125 + (0.2199999988079071044921875 * _9231));
    col = mix(col, moon, vec3(smoothstep(MR + AA, MR - AA, mr)));
    vec2 param_4 = vec2((q.x * 1.5) + (T * 0.0199999995529651641845703125), q.y * 5.0);
    float _9262 = fbm(param_4);
    col += (((_516.c2.xyz * 0.100000001490116119384765625) * _9262) * smoothstep(0.0, -0.5, q.y));
    vec2 param_5 = q;
    float param_6 = T * 0.60000002384185791015625;
    float param_7 = 15.0;
    float param_8 = 11.0;
    col += (((_516.c2.xyz * 0.5) * petals(param_5, param_6, param_7, param_8)) * 0.449999988079071044921875);
    vec2 b = q + vec2(0.0040000001899898052215576171875 * sin(T * 0.60000002384185791015625), 0.0030000000260770320892333984375 * sin((T * 0.800000011920928955078125) + 1.0));
    float bd = 1.0;
    vec2 a0 = vec2((-hx) - 0.0199999995529651641845703125, 0.4000000059604644775390625);
    for (int i = 0; i < 6; i++)
    {
        float fi = float(i);
        vec2 a1 = a0 + vec2(0.17000000178813934326171875, ((-0.01200000010430812835693359375) - (0.02199999988079071044921875 * fi)) + (0.0350000001490116119384765625 * sin(fi * 2.2999999523162841796875)));
        vec2 param_9 = b;
        vec2 param_10 = a0;
        vec2 param_11 = a1;
        bd = min(bd, sdSeg(param_9, param_10, param_11) - (0.0130000002682209014892578125 - (0.00179999996908009052276611328125 * fi)));
        vec2 tw = a1 + vec2(0.100000001490116119384765625, ((mod(fi, 2.0) < 0.5) ? 0.085000000894069671630859375 : (-0.07500000298023223876953125)) * (1.0 - (0.100000001490116119384765625 * fi)));
        vec2 param_12 = b;
        vec2 param_13 = a1;
        vec2 param_14 = tw;
        bd = min(bd, sdSeg(param_12, param_13, param_14) - 0.00449999980628490447998046875);
        a0 = a1;
    }
    float param_15 = bd;
    col = mix(col, _516.c0.xyz * 0.449999988079071044921875, vec3(fill(param_15)));
    for (int i_1 = 0; i_1 < 40; i_1++)
    {
        float fi_1 = float(i_1);
        vec2 param_16 = vec2(fi_1 * 1.7000000476837158203125, 4.400000095367431640625);
        vec2 hh = hash2(param_16);
        float along = hh.x * 1.12000000476837158203125;
        float seg = along / 0.17000000178813934326171875;
        float by = ((0.4000000059604644775390625 - (0.01200000010430812835693359375 * seg)) - ((0.010999999940395355224609375 * seg) * (seg - 1.0))) + ((hh.y - 0.5) * 0.1500000059604644775390625);
        vec2 fp = b - vec2(((-hx) - 0.0199999995529651641845703125) + along, by);
        float fr = length(fp);
        if (fr > 0.0500000007450580596923828125)
        {
            continue;
        }
        float fa = atan(fp.y, fp.x) + fi_1;
        float rad = (0.01899999938905239105224609375 + (0.0130000002682209014892578125 * fract(hh.y * 9.0))) * (0.7799999713897705078125 + (0.2199999988079071044921875 * cos(fa * 5.0)));
        float fl = smoothstep(rad + AA, rad - AA, fr);
        vec3 fc = mix(mix(_516.c3.xyz, vec3(1.0), vec3(0.300000011920928955078125)), _516.c2.xyz, vec3(smoothstep(0.0, rad, fr)));
        col = mix(col, fc, vec3(fl * 0.949999988079071044921875));
        col += ((_516.c2.xyz * 0.0500000007450580596923828125) * exp((-fr) * 40.0));
    }
    vec2 param_17 = q;
    float param_18 = T;
    float param_19 = 10.0;
    float param_20 = 3.0;
    col = mix(col, mix(_516.c2.xyz, _516.c3.xyz, vec3(0.3499999940395355224609375)), vec3(petals(param_17, param_18, param_19, param_20) * 0.89999997615814208984375));
    vec2 param_21 = q + vec2(0.300000011920928955078125);
    float param_22 = T * 1.25;
    float param_23 = 6.0;
    float param_24 = 7.0;
    col = mix(col, mix(_516.c2.xyz, _516.c3.xyz, vec3(0.60000002384185791015625)), vec3(petals(param_21, param_22, param_23, param_24) * 0.800000011920928955078125));
    return col;
}

float cryH(vec2 v, float T)
{
    vec2 param = v;
    float param_1 = 0.60000002384185791015625;
    vec2 param_2 = (rot(param, param_1) * 0.550000011920928955078125) + vec2(T * 0.0599999986588954925537109375);
    vec2 param_3 = v;
    float param_4 = 2.099999904632568359375;
    vec2 param_5 = ((rot(param_3, param_4) * 1.7000000476837158203125) - vec2(T * 0.0500000007450580596923828125)) + vec2(9.0);
    return _noise(param_2) + (0.60000002384185791015625 * _noise(param_5));
}

vec3 cryP(vec2 v, float T)
{
    vec2 param = v;
    float param_1 = T;
    return vec3(v.x + (v.y * 0.5), v.y * 0.866025388240814208984375, cryH(param, param_1) * 0.699999988079071044921875);
}

vec3 sCrystal(vec2 q, float T)
{
    vec2 p = (q * 5.5) + vec2(T * 0.02999999932944774627685546875, T * 0.01200000010430812835693359375);
    vec2 s = vec2(p.x - (p.y * 0.577350318431854248046875), p.y * 1.1547005176544189453125);
    vec2 id = floor(s);
    vec2 f = fract(s);
    float lower = step(f.x + f.y, 1.0);
    vec2 param = id + vec2(1.0 - lower);
    float param_1 = T;
    vec3 A = cryP(param, param_1);
    vec2 param_2 = id + vec2(1.0, 0.0);
    float param_3 = T;
    vec3 B = cryP(param_2, param_3);
    vec2 param_4 = id + vec2(0.0, 1.0);
    float param_5 = T;
    vec3 C = cryP(param_4, param_5);
    vec3 n = normalize(cross(B - A, C - A));
    if (n.z < 0.0)
    {
        n = -n;
    }
    vec3 L = normalize(vec3(cos(T * 0.070000000298023223876953125), sin(T * 0.070000000298023223876953125), 0.85000002384185791015625));
    float dif = clamp(dot(n, L), 0.0, 1.0);
    float hm = clamp(((A.z + B.z) + C.z) / 3.3599998950958251953125, 0.0, 1.0);
    float lit = smoothstep(0.449999988079071044921875, 1.0, dif);
    float param_6 = clamp((hm * 1.2999999523162841796875) - 0.1500000059604644775390625, 0.0, 1.0);
    vec3 col = mix(_516.c0.xyz, pal(param_6), vec3(0.100000001490116119384765625 + ((0.89999997615814208984375 * lit) * lit)));
    float spec = pow(clamp(reflect(-L, n).z, 0.0, 1.0), 40.0);
    col += ((mix(_516.c3.xyz, vec3(1.0), vec3(0.4000000059604644775390625)) * spec) * 0.449999988079071044921875);
    float e = min(min(f.x, f.y), abs((1.0 - f.x) - f.y));
    col += ((_516.c3.xyz * 0.100000001490116119384765625) * smoothstep(0.0350000001490116119384765625, 0.0, e));
    return col;
}

vec3 trainAbove(vec2 q, float T, float hx, float hz)
{
    vec3 col = mix(_516.c1.xyz, _516.c0.xyz, vec3(smoothstep(-0.119999997317790985107421875, 0.550000011920928955078125, q.y)));
    vec2 param = q + vec2(2.0);
    float param_1 = 75.0;
    float param_2 = T;
    col += (((vec3(1.0) * stars(param, param_1, param_2)) * 0.550000011920928955078125) * smoothstep(0.0, 0.3499999940395355224609375, q.y));
    vec2 mp = q - vec2((-hx) * 0.550000011920928955078125, 0.300000011920928955078125);
    float mr = length(mp);
    col += (_516.c3.xyz * ((0.1599999964237213134765625 * exp((-mr) * 6.0)) + (0.0599999986588954925537109375 * exp((-mr) * 1.7999999523162841796875))));
    vec2 param_3 = mp * 30.0;
    float _9823 = fbm(param_3);
    col = mix(col, mix(_516.c3.xyz, vec3(1.0), vec3(0.5)) * (0.85000002384185791015625 + (0.1500000059604644775390625 * _9823)), vec3(smoothstep(0.0419999994337558746337890625 + AA, 0.0419999994337558746337890625 - AA, mr)));
    float param_4 = (q.x * 0.89999997615814208984375) + 3.0;
    float param_5 = 2.0;
    float param_6 = 0.07999999821186065673828125;
    float param_7 = 0.4199999868869781494140625;
    float m1 = ridge(param_4, param_5, param_6, param_7);
    float snow = smoothstep(m1 - 0.0599999986588954925537109375, m1 - 0.004999999888241291046142578125, q.y) * smoothstep(0.0, 0.119999997317790985107421875, m1);
    col = mix(col, mix(mix(_516.c1.xyz, _516.c0.xyz, vec3(0.20000000298023223876953125)) * 1.10000002384185791015625, mix(_516.c3.xyz, vec3(1.0), vec3(0.60000002384185791015625)) * 0.300000011920928955078125, vec3(snow * 0.449999988079071044921875)), vec3(smoothstep(m1 + AA, m1 - AA, q.y)));
    float param_8 = (q.x * 1.2999999523162841796875) + 9.0;
    float param_9 = 5.0;
    float param_10 = -0.0199999995529651641845703125;
    float param_11 = 0.1599999964237213134765625;
    float m2 = ridge(param_8, param_9, param_10, param_11);
    col = mix(col, mix(_516.c0.xyz, _516.c1.xyz, vec3(0.3499999940395355224609375)), vec3(smoothstep(m2 + AA, m2 - AA, q.y)));
    bool _9920 = q.y < m2;
    bool _9927;
    if (_9920)
    {
        _9927 = q.y > hz;
    }
    else
    {
        _9927 = _9920;
    }
    if (_9927)
    {
        vec2 vg = vec2(q.x * 110.0, q.y * 110.0);
        vec2 param_12 = floor(vg);
        float vh = hash(param_12);
        col += ((vec3(0.699999988079071044921875, 0.546000003814697265625, 0.314999997615814208984375) * step(0.992999970912933349609375, vh)) * smoothstep(0.300000011920928955078125, 0.0, length(fract(vg) - vec2(0.5))));
    }
    col = mix(col, mix(_516.c1.xyz, _516.c0.xyz, vec3(0.5)) * 0.89999997615814208984375, vec3(smoothstep(0.039999999105930328369140625, 0.0, q.y - hz) * 0.5));
    float deck = -0.0599999986588954925537109375;
    bool _9982 = q.y < deck;
    bool _9989;
    if (_9982)
    {
        _9989 = q.y > hz;
    }
    else
    {
        _9989 = _9982;
    }
    if (_9989)
    {
        float px = mod(q.x + 0.07999999821186065673828125, 0.1599999964237213134765625) - 0.07999999821186065673828125;
        float hole = max(step(length(vec2(px, (q.y + 0.125) * 1.0)), 0.0579999983310699462890625), step(abs(px), 0.0579999983310699462890625) * step(q.y, -0.125));
        hole *= step(q.y, deck - 0.01200000010430812835693359375);
        vec2 param_13 = q * vec2(220.0, 260.0);
        vec3 st = (((_516.c0.xyz * 0.60000002384185791015625) + (_516.c1.xyz * 0.1599999964237213134765625)) * (0.85000002384185791015625 + (0.1500000059604644775390625 * _noise(param_13)))) + ((_516.c3.xyz * 0.119999997317790985107421875) * smoothstep(deck - 0.006000000052154064178466796875, deck, q.y));
        col = mix(col, st, vec3(1.0 - hole));
    }
    float L = 0.125;
    float span = ((2.0 * hx) + (8.0 * L)) + 0.4000000059604644775390625;
    float head = (mod(T * 0.054999999701976776123046875, span) - hx) - 0.20000000298023223876953125;
    float u = head - q.x;
    float ty = q.y - deck;
    bool _10088 = u > 0.0;
    bool _10095;
    if (_10088)
    {
        _10095 = u < (8.0 * L);
    }
    else
    {
        _10095 = _10088;
    }
    if ((_10095 && (ty > 0.0)) && (ty < 0.034000001847743988037109375))
    {
        float ci = floor(u / L);
        float f = u - (ci * L);
        float body = step(0.004999999888241291046142578125, f) * step(f, L - 0.00200000009499490261077880859375);
        if (ci < 0.5)
        {
            body *= step(ty, 0.034000001847743988037109375 - (max(0.026000000536441802978515625 - f, 0.0) * 0.89999997615814208984375));
        }
        body *= step(ty, 0.0309999994933605194091796875 + (((0.0030000000260770320892333984375 * step(0.5, ci)) * smoothstep(0.006000000052154064178466796875, 0.01200000010430812835693359375, f)) * smoothstep(L - 0.0040000001899898052215576171875, L - 0.00999999977648258209228515625, f)));
        vec3 bc = (mix(_516.c0.xyz, _516.c1.xyz, vec3(0.5)) * 0.800000011920928955078125) + ((_516.c3.xyz * 0.0599999986588954925537109375) * smoothstep(0.0199999995529651641845703125, 0.02999999932944774627685546875, ty));
        float wx = fract((f - 0.01200000010430812835693359375) / 0.01600000075995922088623046875);
        float wl = (((((step(0.01200000010430812835693359375, f) * step(f, L - 0.01200000010430812835693359375)) * step(0.12999999523162841796875, wx)) * step(wx, 0.87000000476837158203125)) * step(0.01200000010430812835693359375, ty)) * step(ty, 0.02199999988079071044921875)) * step(0.5, ci);
        vec2 param_14 = vec2(ci, floor((f - 0.01200000010430812835693359375) / 0.01600000075995922088623046875));
        float on = step(0.1500000059604644775390625, hash(param_14));
        bc = mix(bc, mix(_516.c3.xyz, vec3(1.0, 0.949999988079071044921875, 0.800000011920928955078125), vec3(0.4000000059604644775390625)) * 1.10000002384185791015625, vec3(wl * on));
        if (ci < 0.5)
        {
            bc = mix(bc, _516.c2.xyz * 0.89999997615814208984375, vec3(((step(0.006000000052154064178466796875, f) * step(f, 0.0199999995529651641845703125)) * step(0.01400000043213367462158203125, ty)) * step(ty, 0.0240000002086162567138671875)));
        }
        col = mix(col, bc, vec3(body));
    }
    float tlit = smoothstep(0.0, 0.00999999977648258209228515625, u - L) * smoothstep(8.0 * L, (8.0 * L) - 0.00999999977648258209228515625, u);
    col += ((((_516.c3.xyz * 0.119999997317790985107421875) * tlit) * exp((-max(deck - q.y, 0.0)) * 60.0)) * step(q.y, deck));
    float d = q.x - head;
    if (d > 0.0)
    {
        col += (((mix(_516.c3.xyz, vec3(1.0), vec3(0.60000002384185791015625)) * 0.449999988079071044921875) * exp((-abs((q.y - deck) - 0.01200000010430812835693359375)) / (0.0030000000260770320892333984375 + (d * 0.0900000035762786865234375)))) * exp((-d) * 3.5));
    }
    col += (vec3(0.800000011920928955078125) * exp((-length(q - vec2(head, deck + 0.01200000010430812835693359375))) * 400.0));
    return col;
}

vec3 sTrain(vec2 q, float T)
{
    float hx = (_516.size.x / max(_516.size.y, 1.0)) * 0.5;
    float hz = -0.20000000298023223876953125;
    vec3 col;
    if (q.y > hz)
    {
        vec2 param = q;
        float param_1 = T;
        float param_2 = hx;
        float param_3 = hz;
        col = trainAbove(param, param_1, param_2, param_3);
    }
    else
    {
        float d = hz - q.y;
        vec2 m = vec2(q.x + ((0.004999999888241291046142578125 * sin((q.y * 160.0) + (T * 1.2000000476837158203125))) * (0.300000011920928955078125 + (d * 4.0))), (2.0 * hz) - q.y);
        vec2 param_4 = m;
        float param_5 = T;
        float param_6 = hx;
        float param_7 = hz;
        col = (trainAbove(param_4, param_5, param_6, param_7) * (0.62000000476837158203125 - (0.699999988079071044921875 * d))) + (_516.c0.xyz * 0.2199999988079071044921875);
        float mx = (-hx) * 0.550000011920928955078125;
        vec2 param_8 = floor(vec2(q.x * 150.0, (q.y * 300.0) + (T * 3.0)));
        float glit = step(0.86000001430511474609375, hash(param_8)) * exp((-abs(q.x - mx)) * (14.0 + (30.0 * d)));
        col += ((mix(_516.c3.xyz, vec3(1.0), vec3(0.60000002384185791015625)) * glit) * 0.5);
    }
    float rx = q.x * 140.0;
    float rid = floor(rx);
    vec2 param_9 = vec2(rid, 8.0);
    float rh = hash(param_9);
    float top = (-0.4699999988079071044921875) + ((0.070000000298023223876953125 * rh) * smoothstep(0.300000011920928955078125, 0.89999997615814208984375, abs(q.x / hx)));
    float bend = ((0.4000000059604644775390625 * (q.y + 0.5)) * sin((T * 0.800000011920928955078125) + (rid * 0.300000011920928955078125))) * 0.100000001490116119384765625;
    float blade = step(abs(fract(rx + (bend * 140.0)) - 0.5), 0.180000007152557373046875 * (1.0 - ((q.y + 0.5) / max(top + 0.5, 0.001000000047497451305389404296875))));
    col = mix(col, _516.c0.xyz * 0.4000000059604644775390625, vec3(blade * step(q.y, top)));
    return col;
}

vec3 isleSky(vec2 q, float T, float hx)
{
    vec3 col = mix(_516.c2.xyz, _516.c1.xyz, vec3(smoothstep(-0.25, 0.1500000059604644775390625, q.y)));
    col = mix(col, _516.c0.xyz, vec3(smoothstep(0.100000001490116119384765625, 0.550000011920928955078125, q.y)));
    vec2 sp = q - vec2(hx * 0.3499999940395355224609375, -0.100000001490116119384765625);
    col += (_516.c3.xyz * ((0.5 * exp((-length(sp)) * 7.0)) + (0.25 * exp((-length(sp * vec2(0.4000000059604644775390625, 2.0))) * 3.0))));
    col = mix(col, mix(_516.c3.xyz, vec3(1.0), vec3(0.5)), vec3(smoothstep(0.0500000007450580596923828125 + AA, 0.0500000007450580596923828125 - AA, length(sp)) * 0.89999997615814208984375));
    vec2 param = vec2((q.x * 1.5) + (T * 0.00999999977648258209228515625), q.y * 7.0);
    float _10602 = fbm(param);
    float hc = _10602;
    col += ((((_516.c3.xyz * 0.119999997317790985107421875) * smoothstep(0.5, 0.800000011920928955078125, hc)) * smoothstep(0.0, 0.300000011920928955078125, q.y)) * smoothstep(0.60000002384185791015625, 0.300000011920928955078125, q.y));
    return col;
}

vec4 island(vec2 q, vec2 c, float s, float seed, float T)
{
    vec2 p = (q - c) / vec2(s);
    bool _10633 = abs(p.x) > 1.60000002384185791015625;
    bool _10640;
    if (!_10633)
    {
        _10640 = p.y > 0.89999997615814208984375;
    }
    else
    {
        _10640 = _10633;
    }
    bool _10648;
    if (!_10640)
    {
        _10648 = p.y < (-4.0);
    }
    else
    {
        _10648 = _10640;
    }
    if (_10648)
    {
        return vec4(0.0);
    }
    vec2 param = vec2(p.x * 4.0, seed);
    float top = (0.0599999986588954925537109375 * (1.0 - (p.x * p.x))) + (0.02999999932944774627685546875 * (_noise(param) - 0.5));
    vec2 param_1 = vec2(p.x * 5.0, seed + 3.0);
    float bot = (((-1.10000002384185791015625) * pow(max(1.0 - pow(abs(p.x), 1.39999997615814208984375), 0.0), 0.800000011920928955078125)) - (0.25 * _noise(param_1))) - 0.0500000007450580596923828125;
    float w = 1.0 - smoothstep(0.980000019073486328125, 1.0, abs(p.x));
    float e = (1.5 * AA) / s;
    float body = (smoothstep(top + e, top - e, p.y) * smoothstep(bot - e, bot + e, p.y)) * step(abs(p.x), 1.0);
    vec2 param_2 = p * 3.0;
    vec3 rock = mix(vec3(0.23999999463558197021484375, 0.20000000298023223876953125, 0.23999999463558197021484375), vec3(0.4199999868869781494140625, 0.3300000131130218505859375, 0.300000011920928955078125), vec3(smoothstep(-0.60000002384185791015625, 0.60000002384185791015625, p.x))) * (0.85000002384185791015625 + (0.1500000059604644775390625 * sin((p.y * 18.0) + (_noise(param_2) * 4.0))));
    rock *= (0.60000002384185791015625 + (0.4000000059604644775390625 * smoothstep(bot, 0.0, p.y)));
    float grass = smoothstep(top - 0.119999997317790985107421875, top - 0.070000000298023223876953125, p.y);
    vec3 col = mix(rock, vec3(0.2800000011920928955078125, 0.5, 0.3400000035762786865234375) * (0.800000011920928955078125 + (0.300000011920928955078125 * smoothstep(-0.800000011920928955078125, 0.800000011920928955078125, p.x))), vec3(grass));
    float a = body;
    vec2 tp = p - vec2(0.3499999940395355224609375, top);
    float tr = (step(abs(tp.x), 0.02500000037252902984619140625) * step(0.0, tp.y)) * step(tp.y, 0.300000011920928955078125);
    float cr = min(min(length(tp - vec2(0.0, 0.4199999868869781494140625)) - 0.20000000298023223876953125, length(tp - vec2(-0.14000000059604644775390625, 0.300000011920928955078125)) - 0.1500000059604644775390625), length(tp - vec2(0.14000000059604644775390625, 0.319999992847442626953125)) - 0.14000000059604644775390625);
    float crown = smoothstep(e, -e, cr);
    col = mix(col, vec3(0.20000000298023223876953125, 0.12999999523162841796875, 0.100000001490116119384765625), vec3(tr));
    col = mix(col, vec3(0.2199999988079071044921875, 0.449999988079071044921875, 0.319999992847442626953125) * (0.75 + (0.3499999940395355224609375 * smoothstep(-0.20000000298023223876953125, 0.25, tp.x + (tp.y * 0.5)))), vec3(crown));
    a = max(a, max(tr, crown));
    vec2 wp = p - vec2(-0.62000000476837158203125, top);
    if (wp.y < 0.0)
    {
        float wd = (abs(wp.x + (0.0199999995529651641845703125 * sin(wp.y * 3.0))) - 0.0900000035762786865234375) - (wp.y * (-0.02999999932944774627685546875));
        float fallv = smoothstep(e, -e, wd) * smoothstep(-3.5, -0.5, wp.y);
        vec2 param_3 = vec2(wp.x * 40.0, (wp.y * 6.0) + (T * 3.0));
        float streak = 0.60000002384185791015625 + (0.4000000059604644775390625 * _noise(param_3));
        vec3 wc = (mix(vec3(0.85000002384185791015625, 0.920000016689300537109375, 1.0), _516.c3.xyz, vec3(0.300000011920928955078125)) * streak) * 1.14999997615814208984375;
        float front = max(fallv * (1.0 - body), fallv * step(p.y, bot + 0.0199999995529651641845703125));
        col = mix(col, wc, vec3(max(fallv * (1.0 - body), 0.0)));
        a = max(a, fallv * 0.85000002384185791015625);
        a = max(a, 0.0);
        float mist = exp((-length((wp - vec2(0.0, -3.400000095367431640625)) * vec2(1.0, 1.60000002384185791015625))) * 2.0) * 0.5;
        col = mix(col, vec3(0.89999997615814208984375), vec3(mist * (1.0 - a)));
        a = max(a, mist);
    }
    return vec4(col, a);
}

vec3 sIslands(vec2 q, float T)
{
    float hx = (_516.size.x / max(_516.size.y, 1.0)) * 0.5;
    vec2 param = q;
    float param_1 = T;
    float param_2 = hx;
    vec3 col = isleSky(param, param_1, param_2);
    vec3 skyAt = col;
    float cy = (-0.20000000298023223876953125) + (0.0199999995529651641845703125 * sin((q.x * 3.0) + (T * 0.0500000007450580596923828125)));
    vec2 param_3 = vec2((q.x * 2.5) + (T * 0.01200000010430812835693359375), q.y * 6.0);
    float _11009 = fbm(param_3);
    float cl = _11009;
    float sea = smoothstep(cy + 0.00999999977648258209228515625, cy - 0.014999999664723873138427734375, q.y - (0.070000000298023223876953125 * cl));
    vec2 param_4 = vec2((q.x * 7.0) + (T * 0.0199999995529651641845703125), q.y * 14.0);
    float _11033 = fbm(param_4);
    float puff = _11033;
    vec3 seaC = mix(mix(_516.c1.xyz, _516.c0.xyz, vec3(0.300000011920928955078125)), mix(_516.c3.xyz, vec3(1.0), vec3(0.449999988079071044921875)), vec3(smoothstep(0.449999988079071044921875, 0.75, puff) * smoothstep(cy - 0.300000011920928955078125, cy, q.y)));
    seaC += (((_516.c3.xyz * 0.25) * exp((-abs(q.x - (hx * 0.3499999940395355224609375))) * 3.0)) * smoothstep(cy - 0.1500000059604644775390625, cy, q.y));
    float _11105;
    for (int i = 0; i < 6; i++)
    {
        float fi = float(i);
        float near = step(2.5, fi);
        vec2 param_5 = vec2(fi, 6.599999904632568359375);
        float h = hash(param_5);
        if (near > 0.5)
        {
            _11105 = 0.100000001490116119384765625 + (0.0500000007450580596923828125 * fract(h * 3.0));
        }
        else
        {
            _11105 = 0.02999999932944774627685546875 + (0.0199999995529651641845703125 * fract(h * 3.0));
        }
        float s = _11105;
        vec2 c = vec2(((fract((h * 7.69999980926513671875) + (fi * 0.37000000476837158203125)) - 0.5) * 1.7000000476837158203125) * hx, (((near > 0.5) ? (-0.0199999995529651641845703125) : 0.07999999821186065673828125) + (0.119999997317790985107421875 * fract(h * 5.099999904632568359375))) + (0.01200000010430812835693359375 * sin((T * 0.3499999940395355224609375) + (fi * 2.0))));
        if (i == 4)
        {
            c.x = (-hx) * 0.4199999868869781494140625;
        }
        if (i == 5)
        {
            c.x = hx * 0.0500000007450580596923828125;
        }
        if (i == 3)
        {
            c.x = hx * 0.60000002384185791015625;
        }
        vec2 param_6 = q;
        vec2 param_7 = c;
        float param_8 = s;
        float param_9 = fi * 3.099999904632568359375;
        float param_10 = T;
        vec4 isl = island(param_6, param_7, param_8, param_9, param_10);
        vec3 ic = isl.xyz * mix(vec3(1.0), _516.c3.xyz * 1.2999999523162841796875, vec3(0.25));
        ic = mix(ic, skyAt, vec3((near > 0.5) ? 0.119999997317790985107421875 : 0.550000011920928955078125));
        col = mix(col, ic, vec3(isl.w));
        if (i == 2)
        {
            col = mix(col, seaC, vec3(sea));
        }
    }
    for (int i_1 = 0; i_1 < 7; i_1++)
    {
        float fi_1 = float(i_1);
        vec2 bp = vec2(((mod((T * 0.02500000037252902984619140625) + (fi_1 * 0.0350000001490116119384765625), (2.0 * hx) + 0.4000000059604644775390625) - hx) - 0.20000000298023223876953125) - (fi_1 * 0.00999999977648258209228515625), (0.2199999988079071044921875 + (0.0199999995529651641845703125 * sin(fi_1 * 2.2999999523162841796875))) + (0.00999999977648258209228515625 * fi_1));
        vec2 p = (q - bp) * 420.0;
        float flap = sin((T * 6.0) + (fi_1 * 1.7000000476837158203125)) * 0.60000002384185791015625;
        float wing = abs(p.y - ((abs(p.x) * flap) * 0.800000011920928955078125)) - 0.60000002384185791015625;
        col = mix(col, _516.c0.xyz * 0.89999997615814208984375, vec3((smoothstep(0.89999997615814208984375, 0.0, wing) * step(abs(p.x), 4.0)) * 0.60000002384185791015625));
    }
    return col;
}

void main()
{
    AA = 0.001000000047497451305389404296875;
    vec2 uv = qt_TexCoord0;
    float asp = _516.size.x / max(_516.size.y, 1.0);
    vec2 q = vec2((uv.x - 0.5) * asp, 0.5 - uv.y);
    AA = 1.0 / max(_516.size.y, 1.0);
    float T = _516.time;
    float e = _516.opt.w;
    int m = int(_516.mode + 0.5);
    vec3 col;
    if (m == 0)
    {
        vec2 param = q;
        float param_1 = T;
        col = sWarp(param, param_1);
    }
    else
    {
        if (m == 1)
        {
            vec2 param_2 = q;
            float param_3 = T;
            vec3 _11357 = sTunnel(param_2, param_3);
            col = _11357;
        }
        else
        {
            if (m == 2)
            {
                vec2 param_4 = uv;
                float param_5 = T;
                col = sCode(param_4, param_5);
            }
            else
            {
                if (m == 3)
                {
                    vec2 param_6 = q;
                    float param_7 = T;
                    col = sPlasma(param_6, param_7);
                }
                else
                {
                    if (m == 4)
                    {
                        vec2 param_8 = q;
                        float param_9 = T;
                        col = sStorm(param_8, param_9);
                    }
                    else
                    {
                        if (m == 5)
                        {
                            vec2 param_10 = q;
                            float param_11 = T;
                            col = sFire(param_10, param_11);
                        }
                        else
                        {
                            if (m == 6)
                            {
                                vec2 param_12 = q;
                                float param_13 = T;
                                col = sFireworks(param_12, param_13);
                            }
                            else
                            {
                                if (m == 7)
                                {
                                    vec2 param_14 = q;
                                    float param_15 = T;
                                    col = sGalaxy(param_14, param_15);
                                }
                                else
                                {
                                    if (m == 8)
                                    {
                                        vec2 param_16 = q;
                                        float param_17 = T;
                                        col = sHole(param_16, param_17);
                                    }
                                    else
                                    {
                                        if (m == 9)
                                        {
                                            vec2 param_18 = q;
                                            float param_19 = T;
                                            col = sOcean(param_18, param_19);
                                        }
                                        else
                                        {
                                            if (m == 10)
                                            {
                                                vec2 param_20 = q;
                                                float param_21 = T;
                                                vec3 _11447 = sKaleido(param_20, param_21);
                                                col = _11447;
                                            }
                                            else
                                            {
                                                if (m == 11)
                                                {
                                                    vec2 param_22 = q;
                                                    float param_23 = T;
                                                    col = sPlexus(param_22, param_23);
                                                }
                                                else
                                                {
                                                    if (m == 12)
                                                    {
                                                        vec2 param_24 = q;
                                                        float param_25 = T;
                                                        float param_26 = e;
                                                        float param_27 = asp;
                                                        col = sEq(param_24, param_25, param_26, param_27);
                                                    }
                                                    else
                                                    {
                                                        if (m == 13)
                                                        {
                                                            vec2 param_28 = q;
                                                            float param_29 = T;
                                                            col = sOrbits(param_28, param_29);
                                                        }
                                                        else
                                                        {
                                                            if (m == 14)
                                                            {
                                                                vec2 param_30 = q;
                                                                float param_31 = T;
                                                                col = sBubbles(param_30, param_31);
                                                            }
                                                            else
                                                            {
                                                                if (m == 15)
                                                                {
                                                                    vec2 param_32 = q;
                                                                    float param_33 = T;
                                                                    col = sMeteors(param_32, param_33);
                                                                }
                                                                else
                                                                {
                                                                    if (m == 16)
                                                                    {
                                                                        vec2 param_34 = q;
                                                                        float param_35 = T;
                                                                        col = sMeadow(param_34, param_35);
                                                                    }
                                                                    else
                                                                    {
                                                                        if (m == 17)
                                                                        {
                                                                            vec2 param_36 = q;
                                                                            float param_37 = T;
                                                                            col = sHighway(param_36, param_37);
                                                                        }
                                                                        else
                                                                        {
                                                                            if (m == 18)
                                                                            {
                                                                                vec2 param_38 = q;
                                                                                float param_39 = T;
                                                                                col = sVortex(param_38, param_39);
                                                                            }
                                                                            else
                                                                            {
                                                                                if (m == 19)
                                                                                {
                                                                                    vec2 param_40 = q;
                                                                                    float param_41 = T;
                                                                                    col = sRibbons(param_40, param_41);
                                                                                }
                                                                                else
                                                                                {
                                                                                    if (m == 20)
                                                                                    {
                                                                                        vec2 param_42 = q;
                                                                                        float param_43 = T;
                                                                                        col = sGlobe(param_42, param_43);
                                                                                    }
                                                                                    else
                                                                                    {
                                                                                        if (m == 21)
                                                                                        {
                                                                                            vec2 param_44 = q;
                                                                                            float param_45 = T;
                                                                                            col = sDNA(param_44, param_45);
                                                                                        }
                                                                                        else
                                                                                        {
                                                                                            if (m == 22)
                                                                                            {
                                                                                                vec2 param_46 = q;
                                                                                                float param_47 = T;
                                                                                                col = sAuroraLake(param_46, param_47);
                                                                                            }
                                                                                            else
                                                                                            {
                                                                                                if (m == 23)
                                                                                                {
                                                                                                    vec2 param_48 = q;
                                                                                                    float param_49 = T;
                                                                                                    col = sChrome(param_48, param_49);
                                                                                                }
                                                                                                else
                                                                                                {
                                                                                                    if (m == 24)
                                                                                                    {
                                                                                                        vec2 param_50 = q;
                                                                                                        float param_51 = T;
                                                                                                        col = sNeonCity(param_50, param_51);
                                                                                                    }
                                                                                                    else
                                                                                                    {
                                                                                                        if (m == 25)
                                                                                                        {
                                                                                                            vec2 param_52 = q;
                                                                                                            float param_53 = T;
                                                                                                            col = sPlanet(param_52, param_53);
                                                                                                        }
                                                                                                        else
                                                                                                        {
                                                                                                            if (m == 26)
                                                                                                            {
                                                                                                                vec2 param_54 = q;
                                                                                                                float param_55 = T;
                                                                                                                col = sLayers(param_54, param_55);
                                                                                                            }
                                                                                                            else
                                                                                                            {
                                                                                                                if (m == 27)
                                                                                                                {
                                                                                                                    vec2 param_56 = q;
                                                                                                                    float param_57 = T;
                                                                                                                    col = sDeep(param_56, param_57);
                                                                                                                }
                                                                                                                else
                                                                                                                {
                                                                                                                    if (m == 28)
                                                                                                                    {
                                                                                                                        vec2 param_58 = q;
                                                                                                                        float param_59 = T;
                                                                                                                        col = sEclipse(param_58, param_59);
                                                                                                                    }
                                                                                                                    else
                                                                                                                    {
                                                                                                                        if (m == 29)
                                                                                                                        {
                                                                                                                            vec2 param_60 = q;
                                                                                                                            float param_61 = T;
                                                                                                                            col = sLanterns(param_60, param_61);
                                                                                                                        }
                                                                                                                        else
                                                                                                                        {
                                                                                                                            if (m == 30)
                                                                                                                            {
                                                                                                                                vec2 param_62 = q;
                                                                                                                                float param_63 = T;
                                                                                                                                col = sSakura(param_62, param_63);
                                                                                                                            }
                                                                                                                            else
                                                                                                                            {
                                                                                                                                if (m == 31)
                                                                                                                                {
                                                                                                                                    vec2 param_64 = q;
                                                                                                                                    float param_65 = T;
                                                                                                                                    col = sCrystal(param_64, param_65);
                                                                                                                                }
                                                                                                                                else
                                                                                                                                {
                                                                                                                                    if (m == 32)
                                                                                                                                    {
                                                                                                                                        vec2 param_66 = q;
                                                                                                                                        float param_67 = T;
                                                                                                                                        col = sTrain(param_66, param_67);
                                                                                                                                    }
                                                                                                                                    else
                                                                                                                                    {
                                                                                                                                        vec2 param_68 = q;
                                                                                                                                        float param_69 = T;
                                                                                                                                        col = sIslands(param_68, param_69);
                                                                                                                                    }
                                                                                                                                }
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    col *= (1.0 + (0.100000001490116119384765625 * e));
    vec2 p = vec2(q.x / asp, q.y);
    col *= mix(1.0, 1.0 - (1.2000000476837158203125 * dot(p, p)), _516.opt.y);
    col *= _516.opt.z;
    vec2 param_70 = gl_FragCoord.xy;
    vec2 param_71 = gl_FragCoord.xy + vec2(17.299999237060546875);
    col += vec3(((hash(param_70) + hash(param_71)) - 1.0) / 255.0);
    fragColor = vec4(max(col, vec3(0.0)), 1.0) * _516.qt_Opacity;
}

