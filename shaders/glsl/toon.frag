#version 150

const vec2 _12710[7] = vec2[](vec2(0.62000000476837158203125, 0.300000011920928955078125), vec2(0.439999997615814208984375, 0.4000000059604644775390625), vec2(0.7599999904632568359375, 0.07999999821186065673828125), vec2(-0.699999988079071044921875, -0.319999992847442626953125), vec2(-0.5, -0.430000007152557373046875), vec2(-0.829999983310699462890625, -0.100000001490116119384765625), vec2(0.300000011920928955078125, -0.430000007152557373046875));
const float _12717[7] = float[](0.1500000059604644775390625, 0.097999997437000274658203125, 0.108000002801418304443359375, 0.15800000727176666259765625, 0.092000000178813934326171875, 0.087999999523162841796875, 0.07400000095367431640625);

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

uniform buf _1920;

in vec2 qt_TexCoord0;
out vec4 fragColor;
float AA;
float ASP;

float hash(vec2 p)
{
    vec3 q = fract(p.xyx * 0.103100001811981201171875);
    q += vec3(dot(q, q.yzx + vec3(33.3300018310546875)));
    return fract((q.x + q.y) * q.z);
}

vec2 hash2(vec2 p)
{
    vec2 param = p;
    vec2 param_1 = p + vec2(19.1900005340576171875);
    return vec2(hash(param), hash(param_1));
}

vec3 starLayer(vec2 q, float sc, float dens, float t)
{
    vec2 g = q * sc;
    vec2 id = floor(g);
    vec2 f = fract(g) - vec2(0.5);
    vec2 param = id + vec2(7.69999980926513671875);
    float h = hash(param);
    if (h > dens)
    {
        return vec3(0.0);
    }
    vec2 param_1 = id;
    vec2 o = (hash2(param_1) - vec2(0.5)) * 0.699999988079071044921875;
    vec2 param_2 = id + vec2(3.099999904632568359375);
    float mag = pow(hash(param_2), 5.0);
    float d = length(f - o) / sc;
    float r = max(AA * 0.800000011920928955078125, 0.00069999997504055500030517578125 + (0.00120000005699694156646728515625 * mag));
    vec2 param_3 = id + vec2(5.0);
    float tw = 0.75 + (0.25 * sin((t * (0.60000002384185791015625 + (1.7999999523162841796875 * hash(param_3)))) + (h * 400.0)));
    float b = (exp(((-d) * d) / (r * r)) * (0.2199999988079071044921875 + (0.89999997615814208984375 * mag))) + ((((mag * mag) * 4.5000001591688487678766250610352e-06) / ((d * d) + 1.9999999494757503271102905273438e-05)) * smoothstep(0.5, 0.20000000298023223876953125, length(f - o)));
    vec2 param_4 = id + vec2(11.0);
    vec3 tint = mix(vec3(1.0, 0.819999992847442626953125, 0.660000026226043701171875), vec3(0.7200000286102294921875, 0.839999973773956298828125, 1.0), vec3(hash(param_4)));
    return (tint * b) * tw;
}

vec3 starField(vec2 q, float t)
{
    vec2 param = q;
    float param_1 = 15.0;
    float param_2 = 0.5;
    float param_3 = t;
    vec2 param_4 = q + vec2(3.7000000476837158203125);
    float param_5 = 34.0;
    float param_6 = 0.319999992847442626953125;
    float param_7 = t;
    vec2 param_8 = q + vec2(9.1000003814697265625);
    float param_9 = 70.0;
    float param_10 = 0.25;
    float param_11 = t;
    return (starLayer(param, param_1, param_2, param_3) + (starLayer(param_4, param_5, param_6, param_7) * 0.800000011920928955078125)) + (starLayer(param_8, param_9, param_10, param_11) * 0.5);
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

float peaks(inout float x, float seed, float f, float a)
{
    float v = 0.0;
    float k = 1.0;
    x = (x * f) + (seed * 17.299999237060546875);
    for (int i = 0; i < 6; i++)
    {
        vec2 param = vec2(x, seed + (float(i) * 3.099999904632568359375));
        float n = _noise(param);
        v += (k * (1.0 - abs((n * 2.0) - 1.0)));
        x *= 2.0299999713897705078125;
        k *= 0.4600000083446502685546875;
    }
    return a * (v / 1.84000003337860107421875);
}

float fill(float d)
{
    return smoothstep(AA, -AA, d);
}

void lay(inout vec3 col, vec3 c, float d)
{
    float param = d;
    col = mix(col, c, vec3(fill(param)));
}

float billow(inout vec2 p)
{
    float v = 0.0;
    float a = 0.5;
    mat2 m = mat2(vec2(1.60000002384185791015625, 1.2000000476837158203125), vec2(-1.2000000476837158203125, 1.60000002384185791015625));
    for (int i = 0; i < 5; i++)
    {
        vec2 param = p;
        float n = (_noise(param) * 2.0) - 1.0;
        v += (a * (1.0 - (n * n)));
        p = m * p;
        a *= 0.5;
    }
    return v;
}

vec3 cloudSea(inout vec3 col, vec2 q, float T, float hz, vec2 sp, vec3 sh0, vec3 sh1, vec3 hi0, vec3 glow, int from, int to, float seed)
{
    int s = from;
    for (int i = from; i < to; i++)
    {
        float z = float(i) / 7.0;
        if (q.y < (((hz - 0.0320000015199184417724609375) - (0.439999997615814208984375 * pow(z, 1.35000002384185791015625))) - (0.62000000476837158203125 * (0.04500000178813934326171875 + (0.17000000178813934326171875 * z)))))
        {
            s = i;
        }
    }
    for (int i_1 = s; i_1 < to; i_1++)
    {
        float z_1 = float(i_1) / 7.0;
        float f = 6.19999980926513671875 - (4.599999904632568359375 * z_1);
        float base = (hz - 0.01200000010430812835693359375) - (0.439999997615814208984375 * pow(z_1, 1.35000002384185791015625));
        float A = 0.04500000178813934326171875 + (0.17000000178813934326171875 * z_1);
        if (q.y > (base + (A * 1.14999997615814208984375)))
        {
            continue;
        }
        float X = (((q.x * f) + (float(i_1) * 11.30000019073486328125)) + seed) + (T * (0.006000000052154064178466796875 + (0.017999999225139617919921875 * z_1)));
        vec2 cp = vec2(X, (q.y - base) * f);
        vec2 off = vec2(0.0, (float(i_1) * 3.0) - (T * 0.006000000052154064178466796875));
        vec2 param = (cp * vec2(1.14999997615814208984375, 1.35000002384185791015625)) + off;
        float _1575 = billow(param);
        float n = _1575;
        vec2 param_1 = vec2(X * 0.550000011920928955078125, float(i_1));
        float top = base + (A * ((((_noise(param_1) * 1.25) - 0.25) * 0.75) + ((n - 0.62000000476837158203125) * 1.14999997615814208984375)));
        vec2 ld = normalize(vec2(sp.x - q.x, max(sp.y - q.y, 0.25)));
        vec2 param_2 = ((cp + (ld * 0.100000001490116119384765625)) * vec2(1.14999997615814208984375, 1.35000002384185791015625)) + off;
        float _1620 = billow(param_2);
        float n2 = _1620;
        float dt = top - q.y;
        float lit = clamp(((0.4600000083446502685546875 + ((n - n2) * 2.599999904632568359375)) + (0.4199999868869781494140625 * exp((-max(dt, 0.0)) / (0.300000011920928955078125 * A)))) - (0.300000011920928955078125 * smoothstep(0.0, A * 1.60000002384185791015625, dt)), 0.0, 1.0);
        float near = exp((-abs(q.x - sp.x)) * 1.5);
        vec3 cc = mix(mix(sh0, sh1, vec3(z_1)), mix(hi0, glow, vec3(0.449999988079071044921875 * near)), vec3(lit));
        cc = mix(cc, hi0, vec3((0.4000000059604644775390625 * (1.0 - z_1)) * (1.0 - z_1)));
        float soft = 0.0030000000260770320892333984375 + (0.00999999977648258209228515625 * z_1);
        col = mix(col, cc, vec3(smoothstep(-soft, soft, dt)));
        col += (((((glow * near) * 0.23999999463558197021484375) * exp((-abs(dt - soft)) / (0.0035000001080334186553955078125 + (0.0040000001899898052215576171875 * z_1)))) * (1.0 - (0.5 * z_1))) * step((-soft) * 2.0, dt));
    }
    return col;
}

float rockTex(vec2 p)
{
    vec2 param = p * vec2(1.0, 0.449999988079071044921875);
    float _1737 = fbm(param);
    vec2 param_1 = (p * 2.7000000476837158203125) + vec2(5.0);
    float _1749 = fbm(param_1);
    return (0.550000011920928955078125 * (1.0 - abs((_1737 * 2.0) - 1.0))) + (0.449999988079071044921875 * _1749);
}

float box(vec2 p, vec2 b)
{
    vec2 d = abs(p) - b;
    return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0);
}

float fbm3(inout vec2 p)
{
    float v = 0.0;
    float a = 0.5;
    mat2 m = mat2(vec2(1.60000002384185791015625, 1.2000000476837158203125), vec2(-1.2000000476837158203125, 1.60000002384185791015625));
    for (int i = 0; i < 3; i++)
    {
        vec2 param = p;
        v += (a * _noise(param));
        p = m * p;
        a *= 0.5;
    }
    return v / 0.875;
}

void tower(inout vec3 col, vec2 p, float w, float h, float r, float seed, float haze, vec3 hz, float T)
{
    bool _1882 = abs(p.x) > (w * 2.2000000476837158203125);
    bool _1890;
    if (!_1882)
    {
        _1890 = p.y < (-0.0199999995529651641845703125);
    }
    else
    {
        _1890 = _1882;
    }
    bool _1901;
    if (!_1890)
    {
        _1901 = p.y > ((h + r) + 0.0500000007450580596923828125);
    }
    else
    {
        _1901 = _1890;
    }
    if (_1901)
    {
        return;
    }
    float x = p.x / w;
    float s = clamp(0.4199999868869781494140625 + (0.519999980926513671875 * x), 0.0, 1.0);
    vec3 stone = mix((_1920.c1.xyz * 0.62000000476837158203125) + vec3(0.0199999995529651641845703125), mix(_1920.c3.xyz, vec3(1.0, 0.89999997615814208984375, 0.7799999713897705078125), vec3(0.3499999940395355224609375)) * 0.86000001430511474609375, vec3(s * s));
    float row = floor(p.y / 0.0052000000141561031341552734375);
    vec2 br = vec2(fract((p.x / 0.009499999694526195526123046875) + (0.5 * mod(row, 2.0))), fract(p.y / 0.0052000000141561031341552734375));
    vec2 param = vec2(floor((p.x / 0.009499999694526195526123046875) + (0.5 * mod(row, 2.0))), row + seed);
    stone *= ((0.86000001430511474609375 + (0.14000000059604644775390625 * smoothstep(0.0, 0.180000007152557373046875, min(br.x, br.y)))) + (0.1599999964237213134765625 * (hash(param) - 0.5)));
    vec2 param_1 = (p * 38.0) + vec2(seed);
    float _2001 = fbm3(param_1);
    stone *= (0.800000011920928955078125 + (0.3499999940395355224609375 * _2001));
    vec2 param_2 = p - vec2(0.0, h * 0.5);
    vec2 param_3 = vec2(w, h * 0.5);
    float d = box(param_2, param_3);
    vec3 param_4 = col;
    vec3 param_5 = mix(stone, hz, vec3(haze));
    float param_6 = d;
    lay(param_4, param_5, param_6);
    col = param_4;
    vec2 param_7 = p - vec2(0.0, h - 0.0030000000260770320892333984375);
    vec2 param_8 = vec2(w * 1.17999994754791259765625, 0.00650000013411045074462890625);
    float cr = box(param_7, param_8);
    vec3 param_9 = col;
    vec3 param_10 = mix(stone * (0.7200000286102294921875 + (0.4000000059604644775390625 * step(0.0, (p.y - h) + 0.0030000000260770320892333984375))), hz, vec3(haze));
    float param_11 = cr;
    lay(param_9, param_10, param_11);
    col = param_9;
    if (r > 0.0)
    {
        float t = clamp(((p.y - h) - 0.0030000000260770320892333984375) / r, 0.0, 1.0);
        float rw = (w * 1.34000003337860107421875) * pow(1.0 - t, 1.2200000286102294921875);
        float rd = max(abs(p.x) - rw, (h + 0.0030000000260770320892333984375) - p.y);
        float rs = clamp(0.4000000059604644775390625 + ((0.550000011920928955078125 * p.x) / max(rw, 9.9999997473787516355514526367188e-05)), 0.0, 1.0);
        vec3 slate = mix(mix(_1920.c0.xyz, _1920.c1.xyz, vec3(0.75)), mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.449999988079071044921875)) * 0.920000016689300537109375, vec3(rs * rs));
        vec2 param_12 = vec2(floor(p.x / 0.0040000001899898052215576171875), floor(p.y / 0.0046000001020729541778564453125));
        slate *= ((0.819999992847442626953125 + (0.2599999904632568359375 * smoothstep(0.100000001490116119384765625, 0.60000002384185791015625, fract(p.y / 0.0046000001020729541778564453125)))) - (0.100000001490116119384765625 * hash(param_12)));
        if (p.y < (h + r))
        {
            vec3 param_13 = col;
            vec3 param_14 = mix(slate, hz, vec3(haze));
            float param_15 = rd * 0.800000011920928955078125;
            lay(param_13, param_14, param_15);
            col = param_13;
        }
        vec2 f = p - vec2(0.0, h + r);
        vec2 param_16 = f - vec2(0.0, 0.008000000379979610443115234375);
        vec2 param_17 = vec2(0.00069999997504055500030517578125, 0.0130000002682209014892578125);
        vec3 param_18 = col;
        vec3 param_19 = mix(_1920.c0.xyz, hz, vec3(haze));
        float param_20 = box(param_16, param_17);
        lay(param_18, param_19, param_20);
        col = param_18;
        float fw = 0.02199999988079071044921875;
        float fy = 0.0164999999105930328369140625 + (((0.002199999988079071044921875 * sin(((f.x * 260.0) - (T * 3.400000095367431640625)) + seed)) * f.x) / fw);
        bool _2231 = f.x > 0.0;
        bool _2238;
        if (_2231)
        {
            _2238 = f.x < fw;
        }
        else
        {
            _2238 = _2231;
        }
        if (_2238)
        {
            vec3 param_21 = col;
            vec3 param_22 = mix(mix(vec3(0.62000000476837158203125, 0.119999997317790985107421875, 0.1599999964237213134765625), vec3(0.949999988079071044921875, 0.3400000035762786865234375, 0.23999999463558197021484375), vec3(f.x / fw)), hz, vec3(haze));
            float param_23 = abs(f.y - fy) - (0.004800000227987766265869140625 * (1.0 - (f.x / fw)));
            lay(param_21, param_22, param_23);
            col = param_21;
        }
    }
    else
    {
        float m = step(0.449999988079071044921875, fract((p.x + w) / (w * 0.4000000059604644775390625)));
        if (m > 0.5)
        {
            vec2 param_24 = p - vec2(0.0, h + 0.007000000216066837310791015625);
            vec2 param_25 = vec2(w * 1.17999994754791259765625, 0.00449999980628490447998046875);
            vec3 param_26 = col;
            vec3 param_27 = mix(stone, hz, vec3(haze));
            float param_28 = box(param_24, param_25);
            lay(param_26, param_27, param_28);
            col = param_26;
        }
    }
    for (int i = 0; i < 4; i++)
    {
        vec2 param_29 = vec2(seed, float(i) + 2.0);
        float hh = hash(param_29);
        vec2 v = p - vec2(((hh - 0.5) * w) * 0.89999997615814208984375, h * (0.23999999463558197021484375 + (0.20999999344348907470703125 * float(i))));
        if ((h * (0.23999999463558197021484375 + (0.20999999344348907470703125 * float(i)))) > (h - 0.01600000075995922088623046875))
        {
            break;
        }
        vec2 param_30 = v;
        vec2 param_31 = vec2(0.00209999992512166500091552734375, 0.0041999998502433300018310546875);
        float wd = min(box(param_30, param_31), length(v - vec2(0.0, 0.0041999998502433300018310546875)) - 0.00209999992512166500091552734375);
        vec2 param_32 = vec2(seed + 4.0, float(i));
        float on = step(0.3499999940395355224609375, hash(param_32));
        vec3 param_33 = col;
        vec3 param_34 = mix(mix(_1920.c0.xyz * 0.800000011920928955078125, vec3(1.10000002384185791015625, 0.857999980449676513671875, 0.46200001239776611328125), vec3(on)), hz, vec3(haze * 0.60000002384185791015625));
        float param_35 = wd;
        lay(param_33, param_34, param_35);
        col = param_33;
        col += ((((vec3(1.0, 0.660000026226043701171875, 0.300000011920928955078125) * on) * 0.1599999964237213134765625) * exp((-max(wd, 0.0)) * 150.0)) * (1.0 - haze));
    }
}

float spruce(vec2 p, float H, float seed)
{
    float y = p.y / H;
    bool _839 = (y < (-0.0500000007450580596923828125)) || (y > 1.019999980926513671875);
    bool _850;
    if (!_839)
    {
        _850 = abs(p.x) > (H * 0.23999999463558197021484375);
    }
    else
    {
        _850 = _839;
    }
    if (_850)
    {
        return 1.0;
    }
    float tier = fract((y * 8.0) + (0.1500000059604644775390625 * seed));
    float w = ((H * 0.20999999344348907470703125) * pow(max(1.0 - y, 0.0), 0.85000002384185791015625)) * (0.519999980926513671875 + (0.4799999892711639404296875 * (1.0 - tier)));
    vec2 param = vec2(((p.x * 90.0) / H) * 0.20000000298023223876953125, ((p.y * 60.0) / H) * 0.300000011920928955078125) + vec2(seed);
    w += ((H * 0.01200000010430812835693359375) * (_noise(param) - 0.5));
    float d = abs(p.x) - w;
    if (y < 0.070000000298023223876953125)
    {
        d = abs(p.x) - (H * 0.01400000043213367462158203125);
    }
    return d * 0.800000011920928955078125;
}

float spruceRow(vec2 q, float gy, float cell, float H, float seed)
{
    bool _936 = q.y > (gy + (H * 1.2000000476837158203125));
    bool _949;
    if (!_936)
    {
        _949 = q.y < ((gy - (H * 0.070000000298023223876953125)) - 0.004999999888241291046142578125);
    }
    else
    {
        _949 = _936;
    }
    if (_949)
    {
        return 1.0;
    }
    float d = 1.0;
    float c = floor(q.x / cell);
    for (int k = -1; k <= 1; k++)
    {
        float id = c + float(k);
        vec2 param = vec2(id, seed);
        float r = hash(param);
        vec2 param_1 = vec2(id, seed + 4.0);
        float r2 = hash(param_1);
        float cx = ((id + 0.5) + ((r - 0.5) * 0.800000011920928955078125)) * cell;
        vec2 param_2 = q - vec2(cx, gy - 0.0040000001899898052215576171875);
        float param_3 = H * (0.550000011920928955078125 + (0.60000002384185791015625 * r2));
        float param_4 = r * 9.0;
        d = min(d, spruce(param_2, param_3, param_4));
    }
    return d;
}

vec3 birds(inout vec3 col, vec2 q, float T, vec2 at, vec3 tint)
{
    if (abs((q.y - at.y) - 0.039999999105930328369140625) > 0.07999999821186065673828125)
    {
        return col;
    }
    for (int i = 0; i < 7; i++)
    {
        vec2 param = vec2(float(i), 6.0);
        vec2 h = hash2(param);
        vec2 p = (q - at) - vec2((mod(T * 0.00999999977648258209228515625, ASP + 0.60000002384185791015625) - 0.300000011920928955078125) + (h.x * 0.180000007152557373046875), (h.y * 0.07999999821186065673828125) + (0.00999999977648258209228515625 * sin((T * 0.300000011920928955078125) + (h.x * 9.0))));
        float s = 0.00650000013411045074462890625 + (0.0040000001899898052215576171875 * h.y);
        float x = abs(p.x) / s;
        float f = (0.5 * sin((T * 3.0) + (h.x * 20.0))) + 0.25;
        float b = (abs(((p.y / s) - (x * f)) + ((x * x) * 0.300000011920928955078125)) * s) - (0.000899999984540045261383056640625 * (1.2000000476837158203125 - x));
        col = mix(col, tint, vec3((smoothstep(AA, -AA, b) * step(x, 1.0)) * 0.85000002384185791015625));
    }
    return col;
}

vec3 sCastle(vec2 q, float T)
{
    float hz = -0.100000001490116119384765625;
    vec2 sp = vec2(0.519999980926513671875, 0.04500000178813934326171875);
    float d = length(q - sp);
    float y = q.y - hz;
    vec3 col = mix(_1920.c3.xyz, _1920.c2.xyz, vec3(smoothstep(0.0, 0.2599999904632568359375, y)));
    if (q.y > (hz - 0.064999997615814208984375))
    {
        col = mix(col, _1920.c1.xyz, vec3(smoothstep(0.1599999964237213134765625, 0.579999983310699462890625, y)));
        col = min(col + (_1920.c3.xyz * ((0.4199999868869781494140625 * exp((-d) * 5.0)) + (0.1599999964237213134765625 * exp((-d) * 1.7999999523162841796875)))), vec3(1.0, 0.89999997615814208984375, 0.7799999713897705078125));
        vec2 param = q;
        float param_1 = T;
        col += ((starField(param, param_1) * smoothstep(0.2199999988079071044921875, 0.5, y)) * 0.550000011920928955078125);
        vec2 param_2 = vec2((q.x * 1.5) + (T * 0.0040000001899898052215576171875), (q.y * 6.5) + 1.0);
        float _2506 = fbm(param_2);
        float cn = _2506;
        vec2 param_3 = vec2(((q.x * 1.5) + (T * 0.0040000001899898052215576171875)) + 0.0500000007450580596923828125, (q.y * 6.5) + 0.7200000286102294921875);
        float _2521 = fbm(param_3);
        float cu = _2521;
        col = mix(col, mix(_1920.c1.xyz * 1.10000002384185791015625, mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.64999997615814208984375)), vec3(clamp(0.5 + ((cn - cu) * 3.5), 0.0, 1.0))), vec3((smoothstep(0.449999988079071044921875, 0.7200000286102294921875, cn) * 0.64999997615814208984375) * smoothstep(0.0199999995529651641845703125, 0.20000000298023223876953125, y)));
        col = mix(col, vec3(1.14999997615814208984375, 1.08000004291534423828125, 0.939999997615814208984375), vec3(smoothstep(0.034000001847743988037109375, 0.0309999994933605194091796875, d)));
        for (int i = 0; i < 2; i++)
        {
            float z = float(i);
            float param_4 = q.x;
            float param_5 = 6.0 + (z * 5.0);
            float param_6 = 1.7000000476837158203125 + (0.5 * z);
            float param_7 = 0.20000000298023223876953125 - (0.0500000007450580596923828125 * z);
            float _2596 = peaks(param_4, param_5, param_6, param_7);
            float h = ((hz - 0.00999999977648258209228515625) - (0.02999999932944774627685546875 * z)) + _2596;
            float param_8 = q.x + 0.00999999977648258209228515625;
            float param_9 = 6.0 + (z * 5.0);
            float param_10 = 1.7000000476837158203125 + (0.5 * z);
            float param_11 = 0.20000000298023223876953125 - (0.0500000007450580596923828125 * z);
            float _2620 = peaks(param_8, param_9, param_10, param_11);
            float hd = ((hz - 0.00999999977648258209228515625) - (0.02999999932944774627685546875 * z)) + _2620;
            vec3 m = mix(mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.60000002384185791015625 - (0.20000000298023223876953125 * z))), mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.60000002384185791015625)), vec3(clamp(0.3499999940395355224609375 + ((h - hd) * 9.0), 0.0, 1.0)));
            m = mix(m, mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.550000011920928955078125)), vec3(smoothstep(hz + 0.0900000035762786865234375, hz - 0.0199999995529651641845703125, q.y) * 0.800000011920928955078125));
            vec3 param_12 = col;
            vec3 param_13 = m;
            float param_14 = q.y - h;
            lay(param_12, param_13, param_14);
            col = param_12;
        }
    }
    vec3 cs0 = mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.5));
    vec3 cs1 = _1920.c1.xyz * 0.62000000476837158203125;
    vec3 ch = mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.62000000476837158203125));
    vec3 param_15 = col;
    vec2 param_16 = q;
    float param_17 = T;
    float param_18 = hz;
    vec2 param_19 = sp;
    vec3 param_20 = cs0;
    vec3 param_21 = cs1;
    vec3 param_22 = ch;
    vec3 param_23 = _1920.c3.xyz;
    int param_24 = 0;
    int param_25 = 4;
    float param_26 = 3.0;
    vec3 _2729 = cloudSea(param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24, param_25, param_26);
    col = _2729;
    vec2 c = q - vec2(-0.20000000298023223876953125, -0.07500000298023223876953125);
    vec3 haze = mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.3499999940395355224609375));
    bool _2747 = c.x < 0.4199999868869781494140625;
    bool _2754;
    if (_2747)
    {
        _2754 = c.y < 0.4699999988079071044921875;
    }
    else
    {
        _2754 = _2747;
    }
    if (_2754)
    {
        vec2 param_27 = vec2(c.y * 22.0, 3.0);
        vec2 param_28 = vec2(c.y * 60.0, 7.0);
        float prof = (0.23499999940395355224609375 + (0.0280000008642673492431640625 * (_noise(param_27) - 0.5))) + (0.0199999995529651641845703125 * (_noise(param_28) - 0.5));
        vec2 param_29 = vec2(c.x * 26.0, 5.0);
        float crag = max((abs(c.x + (0.00999999977648258209228515625 * sin(c.y * 14.0))) - prof) - (max(-c.y, 0.0) * 0.319999992847442626953125), (c.y - 0.0040000001899898052215576171875) - (0.01400000043213367462158203125 * _noise(param_29)));
        float rk = 0.5;
        float rk2 = 0.5;
        if (crag < 0.0040000001899898052215576171875)
        {
            vec2 param_30 = c * vec2(20.0, 13.0);
            rk = rockTex(param_30);
            vec2 param_31 = (c + vec2(0.006000000052154064178466796875, 0.0040000001899898052215576171875)) * vec2(20.0, 13.0);
            rk2 = rockTex(param_31);
        }
        float side = clamp((0.439999997615814208984375 + ((rk - rk2) * 3.400000095367431640625)) + (c.x * 1.14999997615814208984375), 0.0, 1.0);
        vec3 rock = mix(_1920.c1.xyz * 0.449999988079071044921875, mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.60000002384185791015625)) * 0.819999992847442626953125, vec3(side * side)) * (0.62000000476837158203125 + (0.60000002384185791015625 * rk));
        vec2 param_32 = c * 40.0;
        float moss = smoothstep(-0.054999999701976776123046875, 0.0, c.y + (0.02999999932944774627685546875 * (_noise(param_32) - 0.5)));
        rock = mix(rock, mix(vec3(0.070000000298023223876953125, 0.10999999940395355224609375, 0.0900000035762786865234375), vec3(0.3400000035762786865234375, 0.3300000131130218505859375, 0.1599999964237213134765625), vec3(side)), vec3(moss * 0.699999988079071044921875));
        rock = mix(rock, haze, vec3(smoothstep(-0.0199999995529651641845703125, -0.3400000035762786865234375, c.y) * 0.550000011920928955078125));
        vec2 b = c - vec2(-0.519999980926513671875, -0.0199999995529651641845703125);
        float ax = (fract(b.x / 0.07500000298023223876953125) - 0.5) * 0.07500000298023223876953125;
        float br = max(abs(b.x + 0.119999997317790985107421875) - 0.4199999868869781494140625, abs(b.y + 0.1500000059604644775390625) - 0.1500000059604644775390625);
        vec2 param_33 = vec2(ax, b.y + 0.17599999904632568359375);
        vec2 param_34 = vec2(0.0280000008642673492431640625, 0.14000000059604644775390625);
        br = max(br, -max(box(param_33, param_34), -1.0));
        br = max(br, -(length(vec2(ax, b.y + 0.03599999845027923583984375)) - 0.0280000008642673492431640625));
        vec3 bs = mix(_1920.c1.xyz * 0.62000000476837158203125, mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.699999988079071044921875)) * 0.800000011920928955078125, vec3(smoothstep(-0.02999999932944774627685546875, 0.02999999932944774627685546875, ax)));
        if (br < 0.0040000001899898052215576171875)
        {
            vec2 param_35 = b * 60.0;
            float _2973 = fbm3(param_35);
            bs *= (0.7799999713897705078125 + (0.4000000059604644775390625 * _2973));
        }
        vec3 param_36 = col;
        vec3 param_37 = mix(bs, haze, vec3(0.20000000298023223876953125 + (smoothstep(-0.0199999995529651641845703125, -0.25, b.y) * 0.60000002384185791015625)));
        float param_38 = br;
        lay(param_36, param_37, param_38);
        col = param_36;
        vec3 param_39 = col;
        vec3 param_40 = rock;
        float param_41 = crag;
        lay(param_39, param_40, param_41);
        col = param_39;
        float fx = ((c.x - 0.16500000655651092529296875) - (0.00999999977648258209228515625 * sin(c.y * 9.0))) + (c.y * 0.0500000007450580596923828125);
        if (c.y < 0.0)
        {
            vec2 param_42 = vec2(fx * 420.0, (c.y * 22.0) + (T * 1.7000000476837158203125));
            col = mix(col, mix(vec3(0.89999997615814208984375, 0.920000016689300537109375, 1.0), _1920.c3.xyz, vec3(0.449999988079071044921875)), vec3(((smoothstep(0.00850000046193599700927734375 - (c.y * 0.04500000178813934326171875), 0.0, abs(fx)) * (0.3499999940395355224609375 + (0.64999997615814208984375 * _noise(param_42)))) * smoothstep(0.0040000001899898052215576171875, -0.00999999977648258209228515625, c.y)) * 0.85000002384185791015625));
        }
        vec2 g = c - vec2(0.0, -0.006000000052154064178466796875);
        vec3 param_43 = col;
        vec2 param_44 = g - vec2(-0.070000000298023223876953125, 0.0);
        float param_45 = 0.0164999999105930328369140625;
        float param_46 = 0.2150000035762786865234375;
        float param_47 = 0.085000000894069671630859375;
        float param_48 = 1.0;
        float param_49 = 0.300000011920928955078125;
        vec3 param_50 = haze;
        float param_51 = T;
        tower(param_43, param_44, param_45, param_46, param_47, param_48, param_49, param_50, param_51);
        col = param_43;
        vec3 param_52 = col;
        vec2 param_53 = g - vec2(0.061999998986721038818359375, 0.0);
        float param_54 = 0.014999999664723873138427734375;
        float param_55 = 0.23499999940395355224609375;
        float param_56 = 0.07999999821186065673828125;
        float param_57 = 2.0;
        float param_58 = 0.2800000011920928955078125;
        vec3 param_59 = haze;
        float param_60 = T;
        tower(param_52, param_53, param_54, param_55, param_56, param_57, param_58, param_59, param_60);
        col = param_52;
        vec3 param_61 = col;
        vec2 param_62 = g - vec2(0.12800000607967376708984375, 0.0);
        float param_63 = 0.014999999664723873138427734375;
        float param_64 = 0.12999999523162841796875;
        float param_65 = 0.061999998986721038818359375;
        float param_66 = 3.0;
        float param_67 = 0.2199999988079071044921875;
        vec3 param_68 = haze;
        float param_69 = T;
        tower(param_61, param_62, param_63, param_64, param_65, param_66, param_67, param_68, param_69);
        col = param_61;
        vec3 param_70 = col;
        vec2 param_71 = g - vec2(-0.13500000536441802978515625, 0.0);
        float param_72 = 0.01600000075995922088623046875;
        float param_73 = 0.14000000059604644775390625;
        float param_74 = 0.06599999964237213134765625;
        float param_75 = 4.0;
        float param_76 = 0.2199999988079071044921875;
        vec3 param_77 = haze;
        float param_78 = T;
        tower(param_70, param_71, param_72, param_73, param_74, param_75, param_76, param_77, param_78);
        col = param_70;
        vec3 param_79 = col;
        vec2 param_80 = g - vec2(0.0040000001899898052215576171875, 0.0);
        float param_81 = 0.048000000417232513427734375;
        float param_82 = 0.185000002384185791015625;
        float param_83 = 0.104999996721744537353515625;
        float param_84 = 5.0;
        float param_85 = 0.14000000059604644775390625;
        vec3 param_86 = haze;
        float param_87 = T;
        tower(param_79, param_80, param_81, param_82, param_83, param_84, param_85, param_86, param_87);
        col = param_79;
        vec3 param_88 = col;
        vec2 param_89 = g - vec2(0.0040000001899898052215576171875, 0.18600000441074371337890625);
        float param_90 = 0.01200000010430812835693359375;
        float param_91 = 0.100000001490116119384765625;
        float param_92 = 0.07500000298023223876953125;
        float param_93 = 6.0;
        float param_94 = 0.14000000059604644775390625;
        vec3 param_95 = haze;
        float param_96 = T;
        tower(param_88, param_89, param_90, param_91, param_92, param_93, param_94, param_95, param_96);
        col = param_88;
        vec3 param_97 = col;
        vec2 param_98 = g - vec2(-0.05200000107288360595703125, 0.0);
        float param_99 = 0.02099999971687793731689453125;
        float param_100 = 0.1500000059604644775390625;
        float param_101 = 0.07999999821186065673828125;
        float param_102 = 7.0;
        float param_103 = 0.07999999821186065673828125;
        vec3 param_104 = haze;
        float param_105 = T;
        tower(param_97, param_98, param_99, param_100, param_101, param_102, param_103, param_104, param_105);
        col = param_97;
        vec3 param_106 = col;
        vec2 param_107 = g - vec2(0.07999999821186065673828125, 0.0);
        float param_108 = 0.02300000004470348358154296875;
        float param_109 = 0.119999997317790985107421875;
        float param_110 = 0.08200000226497650146484375;
        float param_111 = 8.0;
        float param_112 = 0.0599999986588954925537109375;
        vec3 param_113 = haze;
        float param_114 = T;
        tower(param_106, param_107, param_108, param_109, param_110, param_111, param_112, param_113, param_114);
        col = param_106;
        vec3 param_115 = col;
        vec2 param_116 = g - vec2(-0.104999996721744537353515625, 0.0);
        float param_117 = 0.0280000008642673492431640625;
        float param_118 = 0.078000001609325408935546875;
        float param_119 = 0.0;
        float param_120 = 9.0;
        float param_121 = 0.039999999105930328369140625;
        vec3 param_122 = haze;
        float param_123 = T;
        tower(param_115, param_116, param_117, param_118, param_119, param_120, param_121, param_122, param_123);
        col = param_115;
        vec3 param_124 = col;
        vec2 param_125 = g - vec2(0.14000000059604644775390625, 0.0);
        float param_126 = 0.026000000536441802978515625;
        float param_127 = 0.06599999964237213134765625;
        float param_128 = 0.0;
        float param_129 = 10.0;
        float param_130 = 0.039999999105930328369140625;
        vec3 param_131 = haze;
        float param_132 = T;
        tower(param_124, param_125, param_126, param_127, param_128, param_129, param_130, param_131, param_132);
        col = param_124;
        vec3 param_133 = col;
        vec2 param_134 = g - vec2(0.00999999977648258209228515625, 0.0);
        float param_135 = 0.10999999940395355224609375;
        float param_136 = 0.0500000007450580596923828125;
        float param_137 = 0.0;
        float param_138 = 11.0;
        float param_139 = 0.0199999995529651641845703125;
        vec3 param_140 = haze;
        float param_141 = T;
        tower(param_133, param_134, param_135, param_136, param_137, param_138, param_139, param_140, param_141);
        col = param_133;
        vec3 param_142 = col;
        vec2 param_143 = g - vec2(-0.185000002384185791015625, 0.0);
        float param_144 = 0.01899999938905239105224609375;
        float param_145 = 0.09399999678134918212890625;
        float param_146 = 0.056000001728534698486328125;
        float param_147 = 12.0;
        float param_148 = 0.0;
        vec3 param_149 = haze;
        float param_150 = T;
        tower(param_142, param_143, param_144, param_145, param_146, param_147, param_148, param_149, param_150);
        col = param_142;
        vec3 param_151 = col;
        vec2 param_152 = g - vec2(0.18600000441074371337890625, 0.0);
        float param_153 = 0.017999999225139617919921875;
        float param_154 = 0.08200000226497650146484375;
        float param_155 = 0.05200000107288360595703125;
        float param_156 = 13.0;
        float param_157 = 0.0;
        vec3 param_158 = haze;
        float param_159 = T;
        tower(param_151, param_152, param_153, param_154, param_155, param_156, param_157, param_158, param_159);
        col = param_151;
        vec2 gt = g - vec2(0.0, 0.01200000010430812835693359375);
        vec2 param_160 = gt;
        vec2 param_161 = vec2(0.012500000186264514923095703125, 0.01400000043213367462158203125);
        float gd = min(box(param_160, param_161), length(gt - vec2(0.0, 0.01400000043213367462158203125)) - 0.012500000186264514923095703125);
        vec3 param_162 = col;
        vec3 param_163 = mix(vec3(0.20000000298023223876953125, 0.100000001490116119384765625, 0.0599999986588954925537109375), vec3(1.0, 0.660000026226043701171875, 0.300000011920928955078125), vec3(0.550000011920928955078125 * exp(((-gt.y) * 60.0) - 0.60000002384185791015625)));
        float param_164 = gd;
        lay(param_162, param_163, param_164);
        col = param_162;
        col += (vec3(0.14000000059604644775390625, 0.09239999949932098388671875, 0.0419999994337558746337890625) * exp((-max(gd, 0.0)) * 70.0));
        vec2 param_165 = c;
        float param_166 = 0.0040000001899898052215576171875;
        float param_167 = 0.0170000009238719940185546875;
        float param_168 = (0.039999999105930328369140625 * smoothstep(0.02999999932944774627685546875, 0.14000000059604644775390625, abs(c.x))) * step(abs(c.x), 0.2249999940395355224609375);
        float param_169 = 8.0;
        float tr = spruceRow(param_165, param_166, param_167, param_168, param_169);
        vec3 param_170 = col;
        vec3 param_171 = mix(vec3(0.0500000007450580596923828125, 0.0900000035762786865234375, 0.07999999821186065673828125), vec3(0.319999992847442626953125, 0.2599999904632568359375, 0.14000000059604644775390625), vec3(clamp((c.x * 2.2000000476837158203125) + 0.300000011920928955078125, 0.0, 1.0)));
        float param_172 = tr;
        lay(param_170, param_171, param_172);
        col = param_170;
    }
    vec3 param_173 = col;
    vec2 param_174 = q;
    float param_175 = T;
    float param_176 = hz;
    vec2 param_177 = sp;
    vec3 param_178 = cs0;
    vec3 param_179 = cs1;
    vec3 param_180 = ch;
    vec3 param_181 = _1920.c3.xyz;
    int param_182 = 4;
    int param_183 = 8;
    float param_184 = 3.0;
    vec3 _3419 = cloudSea(param_173, param_174, param_175, param_176, param_177, param_178, param_179, param_180, param_181, param_182, param_183, param_184);
    col = _3419;
    vec3 param_185 = col;
    vec2 param_186 = q;
    float param_187 = T;
    vec2 param_188 = vec2(-0.550000011920928955078125, 0.20000000298023223876953125);
    vec3 param_189 = _1920.c0.xyz * 1.2000000476837158203125;
    vec3 _3434 = birds(param_185, param_186, param_187, param_188, param_189);
    return _3434;
}

vec2 rot(vec2 p, float a)
{
    float c = cos(a);
    float s = sin(a);
    return vec2((c * p.x) - (s * p.y), (s * p.x) + (c * p.y));
}

float gauss(float x, float w)
{
    return exp(((-x) * x) / (w * w));
}

vec3 moonAt(inout vec3 col, vec2 p, float R, vec3 tint)
{
    float d = length(p);
    col += (tint * ((0.3400000035762786865234375 * exp(((-max(d - R, 0.0)) * 7.0) / (R * 8.0))) + (0.12999999523162841796875 * exp((-max(d - R, 0.0)) * 2.400000095367431640625))));
    if (d > R)
    {
        return col;
    }
    vec2 u = p / vec2(R);
    vec2 param = (u * 1.7000000476837158203125) + vec2(4.0);
    float _1403 = fbm(param);
    float m = _1403;
    vec2 param_1 = (u * 7.0) + vec2(9.0);
    float _1410 = fbm(param_1);
    float cr = _1410;
    float lum = (0.980000019073486328125 - (0.4199999868869781494140625 * smoothstep(0.4199999868869781494140625, 0.660000026226043701171875, m))) - (0.1599999964237213134765625 * (cr - 0.4000000059604644775390625));
    lum *= (0.800000011920928955078125 + (0.20000000298023223876953125 * sqrt(max(1.0 - dot(u, u), 0.0))));
    return mix(col, (tint * lum) * 1.0499999523162841796875, vec3(smoothstep(R, R - (AA * 2.0), d)));
}

vec3 whaleBody(vec2 p, float T, float s)
{
    float u = p.x;
    float bend = ((0.0599999986588954925537109375 * sin(((u * 2.599999904632568359375) - (T * 0.319999992847442626953125)) + s)) * smoothstep(0.1500000059604644775390625, 1.0, u)) + ((0.100000001490116119384765625 * u) * u);
    float th = (((0.1500000059604644775390625 * pow(clamp(u, 0.0, 1.0), 0.4600000083446502685546875)) * pow(clamp(1.0 - u, 0.0, 1.0), 1.12000000476837158203125)) * 1.7999999523162841796875) + (0.01200000010430812835693359375 * smoothstep(0.0, 0.25, u));
    float c = bend - ((0.02999999932944774627685546875 * smoothstep(0.0, 0.3499999940395355224609375, u)) * (1.0 - u));
    float v = (p.y - c) / max(th, 9.9999997473787516355514526367188e-05);
    float d = abs(p.y - c) - th;
    if (u < 0.100000001490116119384765625)
    {
        d = min(max(d, -u), max(d, length(p - vec2(0.100000001490116119384765625, c)) - 0.11200000345706939697265625));
    }
    d = max(d, max(-u, u - 1.0));
    return vec3(d, u, v);
}

float ell(vec2 p, vec2 r)
{
    float k0 = length(p / r);
    float k1 = length(p / (r * r));
    return (k0 * (k0 - 1.0)) / max(k1, 9.9999997473787516355514526367188e-05);
}

float tcap(vec2 p, vec2 a, vec2 b, float ra, float rb)
{
    vec2 pa = p - a;
    vec2 ba = b - a;
    float h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - (ba * h)) - mix(ra, rb, h);
}

float smin(float a, float b, float k)
{
    float h = clamp(0.5 + ((0.5 * (b - a)) / k), 0.0, 1.0);
    return mix(b, a, h) - ((k * h) * (1.0 - h));
}

float whaleTop(float u, float T, float s)
{
    float bend = ((0.0599999986588954925537109375 * sin(((u * 2.599999904632568359375) - (T * 0.319999992847442626953125)) + s)) * smoothstep(0.1500000059604644775390625, 1.0, u)) + ((0.100000001490116119384765625 * u) * u);
    return (bend + (((0.1500000059604644775390625 * pow(u, 0.4600000083446502685546875)) * pow(1.0 - u, 1.12000000476837158203125)) * 1.7999999523162841796875)) + 0.01200000010430812835693359375;
}

vec3 whale(inout vec3 col, vec2 q, vec2 at, float L, float T, float s, vec2 mp, float haze, vec3 hz)
{
    vec2 param = q - at;
    float param_1 = 0.1599999964237213134765625 + (0.02999999932944774627685546875 * sin((T * 0.1599999964237213134765625) + s));
    vec2 p = rot(param, param_1) / vec2(L);
    bool _3581 = p.x < (-0.1500000059604644775390625);
    bool _3588;
    if (!_3581)
    {
        _3588 = p.x > 1.25;
    }
    else
    {
        _3588 = _3581;
    }
    bool _3596;
    if (!_3588)
    {
        _3596 = abs(p.y) > 0.5;
    }
    else
    {
        _3596 = _3588;
    }
    if (_3596)
    {
        return col;
    }
    float px = AA / L;
    vec2 param_2 = p;
    float param_3 = T;
    float param_4 = s;
    vec3 b = whaleBody(param_2, param_3, param_4);
    float u = clamp(b.y, 0.0, 1.0);
    float v = clamp(b.z, -1.0, 1.0);
    vec3 back = mix(_1920.c0.xyz * 1.2999999523162841796875, _1920.c1.xyz, vec3(0.699999988079071044921875));
    vec3 moonc = _1920.c3.xyz;
    float te = (0.0599999986588954925537109375 * sin((2.599999904632568359375 - (T * 0.319999992847442626953125)) + s)) + 0.100000001490116119384765625;
    float fl = 0.100000001490116119384765625 * sin(((T * 0.319999992847442626953125) - 3.2000000476837158203125) - s);
    vec2 t = p - vec2(0.98500001430511474609375, te);
    vec2 param_5 = t - vec2(0.070000000298023223876953125, 0.061999998986721038818359375 + (fl * 0.300000011920928955078125));
    float param_6 = -0.949999988079071044921875;
    vec2 param_7 = rot(param_5, param_6);
    vec2 param_8 = vec2(0.104999996721744537353515625, 0.03599999845027923583984375);
    vec2 param_9 = t - vec2(0.115000002086162567138671875, 0.05200000107288360595703125 + (fl * 0.300000011920928955078125));
    float param_10 = -0.949999988079071044921875;
    vec2 param_11 = rot(param_9, param_10);
    vec2 param_12 = vec2(0.100000001490116119384765625, 0.034000001847743988037109375);
    float f1 = max(ell(param_7, param_8), -ell(param_11, param_12));
    vec2 param_13 = t - vec2(0.0719999969005584716796875, (-0.039999999105930328369140625) + (fl * 0.300000011920928955078125));
    float param_14 = 0.7200000286102294921875;
    vec2 param_15 = rot(param_13, param_14);
    vec2 param_16 = vec2(0.100000001490116119384765625, 0.0320000015199184417724609375);
    vec2 param_17 = t - vec2(0.115999996662139892578125, (-0.034000001847743988037109375) + (fl * 0.300000011920928955078125));
    float param_18 = 0.7200000286102294921875;
    vec2 param_19 = rot(param_17, param_18);
    vec2 param_20 = vec2(0.0949999988079071044921875, 0.02999999932944774627685546875);
    float f2 = max(ell(param_15, param_16), -ell(param_19, param_20));
    vec2 param_21 = t;
    vec2 param_22 = vec2(-0.0500000007450580596923828125, -0.0040000001899898052215576171875);
    vec2 param_23 = vec2(0.04500000178813934326171875, 0.01200000010430812835693359375);
    float param_24 = 0.0130000002682209014892578125;
    float param_25 = 0.01200000010430812835693359375;
    float param_26 = f1;
    float param_27 = tcap(param_21, param_22, param_23, param_24, param_25);
    float param_28 = 0.0199999995529651641845703125;
    float flk = min(smin(param_26, param_27, param_28), f2);
    vec2 param_29 = t * 40.0;
    vec3 fc = (back * (0.75 + (0.5 * _noise(param_29)))) + (((mix(_1920.c2.xyz, moonc, vec3(0.5)) * 0.300000011920928955078125) * smoothstep(-0.01600000075995922088623046875, 0.0, flk)) * smoothstep(-0.0199999995529651641845703125, 0.0500000007450580596923828125, t.y));
    col = mix(col, mix(fc, hz, vec3(haze)), vec3(smoothstep(px, -px, flk)));
    vec2 param_30 = p - vec2(0.36000001430511474609375, -0.14499999582767486572265625);
    float param_31 = 0.949999988079071044921875 + (0.1599999964237213134765625 * sin((T * 0.300000011920928955078125) + s));
    vec2 param_32 = rot(param_30, param_31);
    vec2 param_33 = vec2(0.104999996721744537353515625, 0.02099999971687793731689453125);
    float ff = ell(param_32, param_33);
    col = mix(col, mix(back * 0.62000000476837158203125, hz, vec3(haze)), vec3(smoothstep(px, -px, ff)));
    float nz = sqrt(max(1.0 - (v * v), 0.0));
    vec2 md = normalize(mp - q);
    vec3 n = normalize(vec3((0.300000011920928955078125 - u) * 0.550000011920928955078125, v, nz * 0.85000002384185791015625));
    float dif = clamp(dot(n, normalize(vec3(md * 0.89999997615814208984375, 0.3499999940395355224609375))), 0.0, 1.0);
    float jaw = ((0.0199999995529651641845703125 - (0.3400000035762786865234375 * smoothstep(0.0, 0.300000011920928955078125, u))) + (0.180000007152557373046875 * smoothstep(0.3499999940395355224609375, 0.62000000476837158203125, u))) - (0.75 * smoothstep(0.550000011920928955078125, 0.85000002384185791015625, u));
    float belly = smoothstep(jaw + 0.0500000007450580596923828125, jaw - 0.0900000035762786865234375, v);
    vec2 param_34 = vec2(u * 9.0, v * 2.2000000476837158203125) + vec2(s);
    float _3877 = fbm3(param_34);
    vec3 skin = back * (0.699999988079071044921875 + (0.64999997615814208984375 * _3877));
    skin = mix(skin, mix(_1920.c2.xyz, moonc, vec3(0.449999988079071044921875)) * 0.7400000095367431640625, vec3(belly));
    float gr = smoothstep(0.100000001490116119384765625, 0.449999988079071044921875, abs(fract((asin(v) + (0.100000001490116119384765625 * u)) * 9.5) - 0.5));
    skin *= mix(1.0, 0.62000000476837158203125 + (0.37999999523162841796875 * gr), belly * smoothstep(0.660000026226043701171875, 0.4199999868869781494140625, u));
    vec3 w = (skin * (0.37999999523162841796875 + (0.949999988079071044921875 * dif))) + (((moonc * 0.4199999868869781494140625) * pow(dif, 3.0)) * smoothstep(0.300000011920928955078125, 0.949999988079071044921875, v));
    vec2 cs = vec2(u * 34.0, v * 6.0);
    vec2 id = floor(cs);
    vec2 param_35 = id + vec2(s * 7.0);
    float h = hash(param_35);
    vec2 param_36 = id + vec2(3.0);
    vec2 o = (hash2(param_36) - vec2(0.5)) * 0.60000002384185791015625;
    vec2 cf = ((fract(cs) - vec2(0.5)) - o) * vec2(L / 34.0, (L * 0.1500000059604644775390625) / 6.0);
    vec2 param_37 = id + vec2(9.0);
    float st = (step(h, 0.3400000035762786865234375) * (1.0 - belly)) * exp((-dot(cf, cf)) / (1.7999999499807017855346202850342e-06 + (3.9999999899009708315134048461914e-06 * hash(param_37))));
    w += (((vec3(0.7200000286102294921875, 0.89999997615814208984375, 1.0) * st) * (0.449999988079071044921875 + (0.449999988079071044921875 * sin((T * 0.800000011920928955078125) + (h * 60.0))))) * smoothstep(0.980000019073486328125, 0.699999988079071044921875, abs(v)));
    vec2 param_38 = vec2(0.20499999821186065673828125, 0.0);
    float param_39 = T;
    float param_40 = s;
    vec2 ey = (p - vec2(0.20499999821186065673828125, (whaleBody(param_38, param_39, param_40).z * 0.0) - 0.034000001847743988037109375)) * L;
    w = mix(w, _1920.c0.xyz * 0.699999988079071044921875, vec3(smoothstep(0.0041999998502433300018310546875, 0.0041999998502433300018310546875 - (AA * 1.5), length(ey))));
    w += (vec3(0.800000011920928955078125) * exp((-dot(ey - vec2(-0.00120000005699694156646728515625, 0.0013999999500811100006103515625), ey - vec2(-0.00120000005699694156646728515625, 0.0013999999500811100006103515625))) / 6.9999998686398612335324287414551e-07));
    w *= (1.0 - ((0.449999988079071044921875 * smoothstep(0.0350000001490116119384765625, 0.0, abs((v - jaw) - 0.0199999995529651641845703125))) * smoothstep(0.2599999904632568359375, 0.180000007152557373046875, u)));
    col = mix(col, mix(w, hz, vec3(haze)), vec3(smoothstep(px, -px, b.x)));
    float param_41 = 0.665000021457672119140625;
    float param_42 = T;
    float param_43 = s;
    vec2 param_44 = p - vec2(0.665000021457672119140625, whaleTop(param_41, param_42, param_43) - 0.00200000009499490261077880859375);
    float param_45 = -0.5;
    vec2 param_46 = rot(param_44, param_45);
    vec2 param_47 = vec2(0.039999999105930328369140625, 0.01400000043213367462158203125);
    float df = max(ell(param_46, param_47), 0.0) + 0.0;
    col = mix(col, mix(back * 0.800000011920928955078125, hz, vec3(haze)), vec3(smoothstep(px, -px, df - 0.0005000000237487256526947021484375) * step(b.x, 0.02999999932944774627685546875)));
    vec2 param_48 = p - vec2(0.300000011920928955078125, -0.115000002086162567138671875);
    float param_49 = 1.019999980926513671875 + (0.180000007152557373046875 * sin(((T * 0.300000011920928955078125) + s) + 0.5));
    vec2 np = rot(param_48, param_49);
    vec2 param_50 = np + vec2(-0.104999996721744537353515625, 0.01200000010430812835693359375 * sin(np.x * 20.0));
    vec2 param_51 = vec2(0.13500000536441802978515625, 0.02700000070035457611083984375);
    float nf = ell(param_50, param_51);
    vec2 param_52 = np * 60.0;
    vec3 nc = mix(back * 1.14999997615814208984375, mix(_1920.c2.xyz, moonc, vec3(0.5)), vec3(smoothstep(0.0, 0.02199999988079071044921875, np.y) * 0.75)) * (0.85000002384185791015625 + (0.300000011920928955078125 * _noise(param_52)));
    return mix(col, mix(nc, hz, vec3(haze)), vec3(smoothstep(px, -px, nf)));
}

vec3 sWhale(vec2 q, float T)
{
    float hz = -0.1599999964237213134765625;
    vec2 mp = vec2(0.4699999988079071044921875, 0.23999999463558197021484375);
    float y = q.y - hz;
    vec3 col = mix(mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.25)), _1920.c2.xyz * 0.75, vec3(smoothstep(0.0, 0.1500000059604644775390625, y)));
    if (q.y > (hz - 0.064999997615814208984375))
    {
        col = mix(col, _1920.c1.xyz, vec3(smoothstep(0.07999999821186065673828125, 0.4000000059604644775390625, y)));
        col = mix(col, _1920.c0.xyz, vec3(smoothstep(0.319999992847442626953125, 0.75, y)));
        vec2 param = q - vec2(-0.20000000298023223876953125, 0.25);
        float param_1 = 0.3499999940395355224609375;
        vec2 b = rot(param, param_1);
        vec2 param_2 = b * 3.0;
        float _4263 = fbm3(param_2);
        float param_3 = b.y + (0.100000001490116119384765625 * (_4263 - 0.5));
        float param_4 = 0.119999997317790985107421875;
        vec2 param_5 = b * 5.0;
        float _4274 = fbm(param_5);
        col += (((mix(_1920.c2.xyz, vec3(0.64999997615814208984375, 0.449999988079071044921875, 0.89999997615814208984375), vec3(0.4000000059604644775390625)) * 0.300000011920928955078125) * gauss(param_3, param_4)) * _4274);
        vec2 param_6 = q;
        float param_7 = T;
        col += (starField(param_6, param_7) * smoothstep(0.0199999995529651641845703125, 0.25, y));
        vec3 param_8 = col;
        vec2 param_9 = q - mp;
        float param_10 = 0.0900000035762786865234375;
        vec3 param_11 = vec3(1.0, 0.949999988079071044921875, 0.86000001430511474609375);
        vec3 _4297 = moonAt(param_8, param_9, param_10, param_11);
        col = _4297;
        vec2 param_12 = vec2((q.x * 1.5) - (T * 0.006000000052154064178466796875), (q.y * 7.0) + 3.0);
        float _4311 = fbm(param_12);
        float wisp = smoothstep(0.5, 0.7799999713897705078125, _4311);
        col = mix(col, mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.3499999940395355224609375)), vec3((wisp * 0.3499999940395355224609375) * smoothstep(0.0, 0.20000000298023223876953125, y)));
    }
    vec3 s0 = mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.64999997615814208984375));
    vec3 s1 = mix(_1920.c0.xyz, _1920.c1.xyz, vec3(0.75));
    vec3 h = mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.5));
    vec3 gl = vec3(1.0, 0.939999997615814208984375, 0.839999973773956298828125);
    vec3 param_13 = col;
    vec2 param_14 = q;
    float param_15 = T;
    float param_16 = hz;
    vec2 param_17 = mp;
    vec3 param_18 = s0;
    vec3 param_19 = s1;
    vec3 param_20 = h;
    vec3 param_21 = gl;
    int param_22 = 0;
    int param_23 = 3;
    float param_24 = 17.0;
    vec3 _4380 = cloudSea(param_13, param_14, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24);
    col = _4380;
    vec3 param_25 = col;
    vec2 param_26 = q;
    vec2 param_27 = vec2((-0.0199999995529651641845703125) + (0.0199999995529651641845703125 * sin(T * 0.0500000007450580596923828125)), 0.07500000298023223876953125 + (0.00999999977648258209228515625 * sin(T * 0.20999999344348907470703125)));
    float param_28 = 0.2700000107288360595703125;
    float param_29 = T;
    float param_30 = 2.400000095367431640625;
    vec2 param_31 = mp;
    float param_32 = 0.300000011920928955078125;
    vec3 param_33 = mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.699999988079071044921875));
    vec3 _4414 = whale(param_25, param_26, param_27, param_28, param_29, param_30, param_31, param_32, param_33);
    col = _4414;
    vec3 param_34 = col;
    vec2 param_35 = q;
    float param_36 = T;
    float param_37 = hz;
    vec2 param_38 = mp;
    vec3 param_39 = s0;
    vec3 param_40 = s1;
    vec3 param_41 = h;
    vec3 param_42 = gl;
    int param_43 = 3;
    int param_44 = 5;
    float param_45 = 17.0;
    vec3 _4436 = cloudSea(param_34, param_35, param_36, param_37, param_38, param_39, param_40, param_41, param_42, param_43, param_44, param_45);
    col = _4436;
    vec3 param_46 = col;
    vec2 param_47 = q;
    vec2 param_48 = vec2((-0.660000026226043701171875) + (0.0199999995529651641845703125 * sin(T * 0.039999999105930328369140625)), (-0.04500000178813934326171875) + (0.01400000043213367462158203125 * sin(T * 0.17000000178813934326171875)));
    float param_49 = 0.800000011920928955078125;
    float param_50 = T * 0.800000011920928955078125;
    float param_51 = 0.0;
    vec2 param_52 = mp;
    float param_53 = 0.0500000007450580596923828125;
    vec3 param_54 = _1920.c1.xyz;
    vec3 _4467 = whale(param_46, param_47, param_48, param_49, param_50, param_51, param_52, param_53, param_54);
    col = _4467;
    for (int i = 0; i < 16; i++)
    {
        vec2 param_55 = vec2(float(i), 31.0);
        vec2 r = hash2(param_55);
        float t = fract((T * 0.0350000001490116119384765625) + r.x);
        vec2 p = q - vec2(((-0.5) + (0.62000000476837158203125 * r.y)) + (t * 0.07999999821186065673828125), (0.0199999995529651641845703125 + ((0.100000001490116119384765625 * r.y) * r.x)) + (t * 0.2199999988079071044921875));
        col += (((vec3(0.699999988079071044921875, 0.87999999523162841796875, 1.0) * exp((-dot(p, p)) / 2.799999947455944493412971496582e-06)) * sin(t * 3.141590118408203125)) * 0.75);
    }
    vec3 param_56 = col;
    vec2 param_57 = q;
    float param_58 = T;
    float param_59 = hz;
    vec2 param_60 = mp;
    vec3 param_61 = s0;
    vec3 param_62 = s1;
    vec3 param_63 = h;
    vec3 param_64 = gl;
    int param_65 = 5;
    int param_66 = 8;
    float param_67 = 17.0;
    vec3 _4552 = cloudSea(param_56, param_57, param_58, param_59, param_60, param_61, param_62, param_63, param_64, param_65, param_66, param_67);
    return _4552;
}

vec3 auroraAt(vec2 q, float T, vec3 lo, vec3 hi)
{
    vec3 col = vec3(0.0);
    for (int i = 0; i < 4; i++)
    {
        float f = float(i);
        vec2 param = vec2((q.x * 3.0) + (f * 7.0), T * 0.0500000007450580596923828125);
        float x = (q.x + (0.100000001490116119384765625 * sin(((q.x * 2.2999999523162841796875) + (T * 0.0500000007450580596923828125)) + (f * 1.7000000476837158203125)))) + (0.0500000007450580596923828125 * (_noise(param) - 0.5));
        vec2 param_1 = vec2(x * 3.599999904632568359375, (T * 0.039999999105930328369140625) + (f * 5.0));
        float base = ((0.0199999995529651641845703125 + (0.07500000298023223876953125 * f)) + ((0.07500000298023223876953125 + (0.00999999977648258209228515625 * f)) * sin(((x * (2.0 + (0.550000011920928955078125 * f))) + ((T * 0.04500000178813934326171875) * (1.0 + (0.20000000298023223876953125 * f)))) + (f * 2.099999904632568359375)))) + (0.0500000007450580596923828125 * (_noise(param_1) - 0.5));
        float h = q.y - base;
        vec2 param_2 = vec2((x * 46.0) + (f * 9.0), T * 0.2199999988079071044921875);
        vec2 param_3 = vec2((x * 15.0) - (T * 0.119999997317790985107421875), f + 3.0);
        float ray = 0.3499999940395355224609375 + ((0.64999997615814208984375 * _noise(param_2)) * (0.5 + _noise(param_3)));
        vec2 param_4 = vec2(((x * 1.5) + (T * 0.0199999995529651641845703125)) + (f * 4.0), (f * 3.0) + (T * 0.014999999664723873138427734375));
        float pres = smoothstep(0.180000007152557373046875, 0.699999988079071044921875, _noise(param_4));
        float cur = (smoothstep(-0.00999999977648258209228515625, 0.01600000075995922088623046875, h) * exp((-max(h, 0.0)) * (6.19999980926513671875 + (1.5 * f)))) * ray;
        col += ((((mix(lo, hi, vec3(smoothstep(0.0199999995529651641845703125, 0.2599999904632568359375, h))) * cur) * 0.699999988079071044921875) + (((lo * 0.1599999964237213134765625) * exp(((-h) * h) * 1900.0)) * ray)) * pres);
        col += (((mix(lo, hi, vec3(0.300000011920928955078125)) * 0.0599999986588954925537109375) * exp(((-h) * h) * 22.0)) * pres);
    }
    return col;
}

vec3 snowRange(inout vec3 col, vec2 q, float base, float seed, float f, float a, vec3 sh, vec3 li, vec3 haze, float lx)
{
    if (q.y > ((base + (a * 1.10000002384185791015625)) + 0.00999999977648258209228515625))
    {
        return col;
    }
    float param = q.x;
    float param_1 = seed;
    float param_2 = f;
    float param_3 = a;
    float _4770 = peaks(param, param_1, param_2, param_3);
    float h = base + _4770;
    float param_4 = q.x + (0.00999999977648258209228515625 * lx);
    float param_5 = seed;
    float param_6 = f;
    float param_7 = a;
    float _4786 = peaks(param_4, param_5, param_6, param_7);
    float h2 = base + _4786;
    if (q.y > (h + 0.00999999977648258209228515625))
    {
        return col;
    }
    float dep = h - q.y;
    float slope = clamp(0.5 + ((h - h2) * 30.0), 0.0, 1.0);
    vec2 param_8 = vec2((q.x * 15.0) + ((dep * 6.0) * (slope - 0.5)), q.y * 17.0) + vec2(seed);
    float rk = rockTex(param_8);
    float sn = smoothstep(0.3400000035762786865234375, 0.60000002384185791015625, (rk + 0.23999999463558197021484375) - (dep * 0.89999997615814208984375));
    vec2 param_9 = vec2(((q.x * 15.0) + (0.119999997317790985107421875 * lx)) + ((dep * 6.0) * (slope - 0.5)), (q.y * 17.0) + 0.07999999821186065673828125) + vec2(seed);
    float fold = clamp(slope + ((rk - rockTex(param_9)) * 2.599999904632568359375), 0.0, 1.0);
    vec3 m = mix(sh * 0.62000000476837158203125, mix(sh, li, vec3(fold)), vec3(sn));
    m = mix(m, haze, vec3(smoothstep(0.0199999995529651641845703125, a * 0.949999988079071044921875, dep) * 0.85000002384185791015625));
    vec3 param_10 = col;
    vec3 param_11 = m;
    float param_12 = q.y - h;
    lay(param_10, param_11, param_12);
    col = param_10;
    return col;
}

float spruceClear(vec2 q, float gy, float cell, float H, float seed, float cx0, float r0, float r1)
{
    bool _1173 = q.y > (gy + (H * 1.2000000476837158203125));
    bool _1185;
    if (!_1173)
    {
        _1185 = q.y < ((gy - (H * 0.070000000298023223876953125)) - 0.004999999888241291046142578125);
    }
    else
    {
        _1185 = _1173;
    }
    if (_1185)
    {
        return 1.0;
    }
    float d = 1.0;
    float c = floor(q.x / cell);
    for (int k = -1; k <= 1; k++)
    {
        float id = c + float(k);
        vec2 param = vec2(id, seed);
        float r = hash(param);
        vec2 param_1 = vec2(id, seed + 4.0);
        float r2 = hash(param_1);
        float cx = ((id + 0.5) + ((r - 0.5) * 0.800000011920928955078125)) * cell;
        float a = abs(cx - cx0);
        if (a < r0)
        {
            continue;
        }
        vec2 param_2 = q - vec2(cx, gy - 0.0040000001899898052215576171875);
        float param_3 = (H * (0.550000011920928955078125 + (0.60000002384185791015625 * r2))) * mix(0.449999988079071044921875, 1.0, smoothstep(r0, r1, a));
        float param_4 = r * 9.0;
        d = min(d, spruce(param_2, param_3, param_4));
    }
    return d;
}

float foxD(vec2 p, float T, float fur)
{
    vec2 param = p - vec2(0.0500000007450580596923828125, 0.2899999916553497314453125);
    vec2 param_1 = vec2(0.17499999701976776123046875, 0.2899999916553497314453125);
    vec2 param_2 = p - vec2(-0.04500000178813934326171875, 0.519999980926513671875);
    vec2 param_3 = vec2(0.115000002086162567138671875, 0.20000000298023223876953125);
    float param_4 = ell(param, param_1);
    float param_5 = ell(param_2, param_3);
    float param_6 = 0.100000001490116119384765625;
    float d = smin(param_4, param_5, param_6);
    vec2 param_7 = p - vec2(0.119999997317790985107421875, 0.1550000011920928955078125);
    vec2 param_8 = vec2(0.185000002384185791015625, 0.1550000011920928955078125);
    float param_9 = d;
    float param_10 = ell(param_7, param_8);
    float param_11 = 0.0500000007450580596923828125;
    d = smin(param_9, param_10, param_11);
    vec2 param_12 = p;
    vec2 param_13 = vec2(-0.0949999988079071044921875, 0.439999997615814208984375);
    vec2 param_14 = vec2(-0.125, 0.02500000037252902984619140625);
    float param_15 = 0.054999999701976776123046875;
    float param_16 = 0.0320000015199184417724609375;
    float param_17 = d;
    float param_18 = tcap(param_12, param_13, param_14, param_15, param_16);
    float param_19 = 0.0500000007450580596923828125;
    d = smin(param_17, param_18, param_19);
    vec2 param_20 = p;
    vec2 param_21 = vec2(-0.02999999932944774627685546875, 0.4000000059604644775390625);
    vec2 param_22 = vec2(-0.054999999701976776123046875, 0.02500000037252902984619140625);
    float param_23 = 0.0500000007450580596923828125;
    float param_24 = 0.0320000015199184417724609375;
    float param_25 = d;
    float param_26 = tcap(param_20, param_21, param_22, param_23, param_24);
    float param_27 = 0.039999999105930328369140625;
    d = smin(param_25, param_26, param_27);
    vec2 param_28 = p;
    vec2 param_29 = vec2(-0.12999999523162841796875, 0.02199999988079071044921875);
    vec2 param_30 = vec2(-0.16500000655651092529296875, 0.017999999225139617919921875);
    float param_31 = 0.02199999988079071044921875;
    float param_32 = 0.01600000075995922088623046875;
    float param_33 = d;
    float param_34 = tcap(param_28, param_29, param_30, param_31, param_32);
    float param_35 = 0.0199999995529651641845703125;
    d = smin(param_33, param_34, param_35);
    vec2 param_36 = p - vec2(-0.085000000894069671630859375, 0.7599999904632568359375);
    vec2 param_37 = vec2(0.1180000007152557373046875, 0.104999996721744537353515625);
    vec2 param_38 = p;
    vec2 param_39 = vec2(-0.12999999523162841796875, 0.76499998569488525390625);
    vec2 param_40 = vec2(-0.300000011920928955078125, 0.790000021457672119140625);
    float param_41 = 0.0579999983310699462890625;
    float param_42 = 0.01600000075995922088623046875;
    float param_43 = ell(param_36, param_37);
    float param_44 = tcap(param_38, param_39, param_40, param_41, param_42);
    float param_45 = 0.0500000007450580596923828125;
    float hd = smin(param_43, param_44, param_45);
    float ear = (0.00999999977648258209228515625 * sin(T * 0.699999988079071044921875)) * step(0.959999978542327880859375, sin(T * 0.23000000417232513427734375));
    vec2 param_46 = p;
    vec2 param_47 = vec2(-0.0199999995529651641845703125, 0.819999992847442626953125);
    vec2 param_48 = vec2(0.02999999932944774627685546875 + ear, 0.98500001430511474609375);
    float param_49 = 0.05200000107288360595703125;
    float param_50 = 0.0030000000260770320892333984375;
    float param_51 = hd;
    float param_52 = tcap(param_46, param_47, param_48, param_49, param_50);
    float param_53 = 0.0199999995529651641845703125;
    hd = smin(param_51, param_52, param_53);
    vec2 param_54 = p;
    vec2 param_55 = vec2(-0.0900000035762786865234375, 0.829999983310699462890625);
    vec2 param_56 = vec2(-0.078000001609325408935546875, 1.0);
    float param_57 = 0.0460000000894069671630859375;
    float param_58 = 0.0030000000260770320892333984375;
    float param_59 = hd;
    float param_60 = tcap(param_54, param_55, param_56, param_57, param_58);
    float param_61 = 0.0199999995529651641845703125;
    hd = smin(param_59, param_60, param_61);
    float param_62 = d;
    float param_63 = hd;
    float param_64 = 0.070000000298023223876953125;
    return smin(param_62, param_63, param_64) + fur;
}

float foxTail(vec2 p, float T)
{
    float w = 0.017999999225139617919921875 * sin(T * 0.800000011920928955078125);
    vec2 param = p;
    vec2 param_1 = vec2(0.20000000298023223876953125, 0.070000000298023223876953125);
    vec2 param_2 = vec2(0.4199999868869781494140625, 0.07500000298023223876953125);
    float param_3 = 0.054999999701976776123046875;
    float param_4 = 0.097999997437000274658203125;
    float d = tcap(param, param_1, param_2, param_3, param_4);
    vec2 param_5 = p;
    vec2 param_6 = vec2(0.4199999868869781494140625, 0.07500000298023223876953125);
    vec2 param_7 = vec2(0.660000026226043701171875, 0.17000000178813934326171875 + w);
    float param_8 = 0.097999997437000274658203125;
    float param_9 = 0.00999999977648258209228515625;
    float param_10 = d;
    float param_11 = tcap(param_5, param_6, param_7, param_8, param_9);
    float param_12 = 0.0500000007450580596923828125;
    return smin(param_10, param_11, param_12);
}

vec3 snowFall(inout vec3 col, vec2 q, float T, vec3 tint, float k)
{
    for (int i = 0; i < 6; i++)
    {
        float z = float(i);
        float sc = 26.0 - (z * 3.7000000476837158203125);
        vec2 p = q * sc;
        p.y += (T * (1.0 + (0.1599999964237213134765625 * z)));
        p.x += ((sin(((T * 0.2199999988079071044921875) + (z * 1.7000000476837158203125)) + (q.y * 2.0)) * 0.60000002384185791015625) + (z * 5.30000019073486328125));
        vec2 id = floor(p);
        vec2 f = fract(p) - vec2(0.5);
        vec2 param = id + vec2(z * 31.0);
        float h = hash(param);
        if (h > (0.4199999868869781494140625 - (0.0500000007450580596923828125 * z)))
        {
            continue;
        }
        vec2 param_1 = id + vec2(z);
        vec2 o = (hash2(param_1) - vec2(0.5)) * 0.60000002384185791015625;
        o.x += (0.119999997317790985107421875 * sin((T * (0.699999988079071044921875 + h)) + (h * 70.0)));
        vec2 param_2 = id + vec2(8.0);
        float r = 0.02999999932944774627685546875 + (0.0350000001490116119384765625 * hash(param_2));
        float soft = 0.02500000037252902984619140625 + (0.017999999225139617919921875 * z);
        col += (((tint * smoothstep(r + soft, r - soft, length(f - o))) * (0.1599999964237213134765625 + (0.0500000007450580596923828125 * z))) * k);
    }
    return col;
}

vec3 sFox(vec2 q, float T)
{
    vec3 lo = _1920.c2.xyz;
    vec3 hi = _1920.c3.xyz;
    vec3 col = mix(_1920.c1.xyz * 1.14999997615814208984375, _1920.c0.xyz, vec3(smoothstep(-0.119999997317790985107421875, 0.449999988079071044921875, q.y)));
    bool low = q.y < (-0.2619999945163726806640625);
    bool _5125 = !low;
    bool _5140;
    if (_5125)
    {
        float param = q.x;
        float param_1 = 22.0;
        float param_2 = 1.35000002384185791015625;
        float param_3 = 0.2700000107288360595703125;
        float _5136 = peaks(param, param_1, param_2, param_3);
        _5140 = q.y > (((-0.14499999582767486572265625) + _5136) - 0.0040000001899898052215576171875);
    }
    else
    {
        _5140 = _5125;
    }
    if (_5140)
    {
        if (q.y > (-0.07999999821186065673828125))
        {
            vec2 param_4 = q;
            float param_5 = T;
            col += ((starField(param_4, param_5) * smoothstep(-0.07999999821186065673828125, 0.1500000059604644775390625, q.y)) * 0.89999997615814208984375);
        }
        vec2 param_6 = q;
        float param_7 = T;
        vec3 param_8 = lo;
        vec3 param_9 = hi;
        col += auroraAt(param_6, param_7, param_8, param_9);
    }
    vec3 sh = mix(_1920.c1.xyz, lo, vec3(0.0599999986588954925537109375));
    vec3 li = mix(vec3(0.660000026226043701171875, 0.7599999904632568359375, 0.939999997615814208984375), lo, vec3(0.20000000298023223876953125));
    vec3 haze = mix(_1920.c1.xyz * 1.2000000476837158203125, lo, vec3(0.23999999463558197021484375));
    if (!low)
    {
        vec3 param_10 = col;
        vec2 param_11 = q;
        float param_12 = -0.14499999582767486572265625;
        float param_13 = 22.0;
        float param_14 = 1.35000002384185791015625;
        float param_15 = 0.2700000107288360595703125;
        vec3 param_16 = sh;
        vec3 param_17 = li * 0.62000000476837158203125;
        vec3 param_18 = haze;
        float param_19 = -1.0;
        vec3 _5212 = snowRange(param_10, param_11, param_12, param_13, param_14, param_15, param_16, param_17, param_18, param_19);
        col = _5212;
        vec3 param_20 = col;
        vec2 param_21 = q;
        float param_22 = -0.189999997615814208984375;
        float param_23 = 37.0;
        float param_24 = 2.099999904632568359375;
        float param_25 = 0.17000000178813934326171875;
        vec3 param_26 = sh * 0.85000002384185791015625;
        vec3 param_27 = li * 0.550000011920928955078125;
        vec3 param_28 = haze * 0.920000016689300537109375;
        float param_29 = -1.0;
        vec3 _5233 = snowRange(param_20, param_21, param_22, param_23, param_24, param_25, param_26, param_27, param_28, param_29);
        col = _5233;
    }
    for (int i = 0; i < 3; i++)
    {
        float z = float(i);
        float H = 0.0500000007450580596923828125 + (0.039999999105930328369140625 * z);
        vec2 param_30 = vec2((q.x * 2.2999999523162841796875) + (z * 4.0), 2.0);
        float g = (((-0.16500000655651092529296875) - (0.0350000001490116119384765625 * z)) + (0.02999999932944774627685546875 * _noise(param_30))) + ((0.02999999932944774627685546875 * z) * smoothstep(0.100000001490116119384765625, 0.89999997615814208984375, abs(q.x + 0.0500000007450580596923828125)));
        float r0 = (i == 2) ? 0.300000011920928955078125 : (-1.0);
        vec2 param_31 = q;
        float param_32 = g;
        float param_33 = (H * 0.4199999868869781494140625) + 0.0040000001899898052215576171875;
        float param_34 = H;
        float param_35 = 51.0 + z;
        float param_36 = -0.0500000007450580596923828125;
        float param_37 = r0;
        float param_38 = r0 + 0.300000011920928955078125;
        float d = spruceClear(param_31, param_32, param_33, param_34, param_35, param_36, param_37, param_38);
        vec2 param_39 = q + vec2(0.00120000005699694156646728515625, 0.004999999888241291046142578125 + (0.00200000009499490261077880859375 * z));
        float param_40 = g;
        float param_41 = (H * 0.4199999868869781494140625) + 0.0040000001899898052215576171875;
        float param_42 = H;
        float param_43 = 51.0 + z;
        float param_44 = -0.0500000007450580596923828125;
        float param_45 = r0;
        float param_46 = r0 + 0.300000011920928955078125;
        float up = spruceClear(param_39, param_40, param_41, param_42, param_43, param_44, param_45, param_46);
        vec3 tc = mix(sh * 0.62000000476837158203125, _1920.c0.xyz, vec3(0.25 + (0.25 * z)));
        tc = mix(tc, li * 0.62000000476837158203125, vec3(smoothstep(-0.00200000009499490261077880859375, 0.004999999888241291046142578125, up) * 0.60000002384185791015625));
        vec2 param_47 = vec2(q.x * 60.0, z);
        vec3 param_48 = col;
        vec3 param_49 = mix(tc, haze, vec3(0.4000000059604644775390625 - (0.180000007152557373046875 * z)));
        float param_50 = min(d, ((q.y - g) - (H * 0.100000001490116119384765625)) - (0.0040000001899898052215576171875 * _noise(param_47)));
        lay(param_48, param_49, param_50);
        col = param_48;
        col = mix(col, haze, vec3((0.3499999940395355224609375 * exp((-abs(q.y - g)) * 45.0)) * (1.0 - (0.3499999940395355224609375 * z))));
    }
    for (int i_1 = 0; i_1 < 3; i_1++)
    {
        float z_1 = float(i_1);
        vec2 param_51 = vec2(q.x * 7.0, z_1 + 30.0);
        float g_1 = (((-0.2150000035762786865234375) - (0.085000000894069671630859375 * z_1)) + ((0.0379999987781047821044921875 + (0.01200000010430812835693359375 * z_1)) * sin(((q.x * (2.0 - (0.300000011920928955078125 * z_1))) + 1.10000002384185791015625) + (z_1 * 2.400000095367431640625)))) + (0.01200000010430812835693359375 * (_noise(param_51) - 0.5));
        float dep = g_1 - q.y;
        if (dep < (-0.00999999977648258209228515625))
        {
            continue;
        }
        float zn = z_1 + 1.0;
        bool _5454 = i_1 < 2;
        bool _5480;
        if (_5454)
        {
            _5480 = q.y < ((((-0.2150000035762786865234375) - (0.085000000894069671630859375 * zn)) + ((0.0379999987781047821044921875 + (0.01200000010430812835693359375 * zn)) * sin(((q.x * (2.0 - (0.300000011920928955078125 * zn))) + 1.10000002384185791015625) + (zn * 2.400000095367431640625)))) - 0.00999999977648258209228515625);
        }
        else
        {
            _5480 = _5454;
        }
        if (_5480)
        {
            continue;
        }
        vec2 param_52 = vec2((q.x * 5.0) + (dep * 6.0), (dep * 30.0) + (z_1 * 7.0));
        float _5498 = fbm(param_52);
        float tx = _5498;
        vec2 param_53 = vec2((q.x * 22.0) + (dep * 40.0), dep * 130.0);
        float _5511 = fbm3(param_53);
        float rp = _5511;
        vec3 sn = mix(sh * 1.10000002384185791015625, li * 0.920000016689300537109375, vec3(clamp(((0.7200000286102294921875 * exp((-dep) * 11.0)) + (0.550000011920928955078125 * (tx - 0.36000001430511474609375))) + (0.180000007152557373046875 * (rp - 0.5)), 0.0, 1.0)));
        sn += (((lo * 0.070000000298023223876953125) * exp((-dep) * 9.0)) + ((hi * 0.0500000007450580596923828125) * tx));
        vec2 param_54 = floor(q / vec2(0.00209999992512166500091552734375));
        float sp = hash(param_54);
        sn += vec3((step(0.996200025081634521484375, sp) * 0.4000000059604644775390625) * (0.5 + (0.5 * sin((T * 1.2000000476837158203125) + (sp * 9000.0)))));
        vec3 param_55 = col;
        vec3 param_56 = sn;
        float param_57 = -dep;
        lay(param_55, param_56, param_57);
        col = param_55;
    }
    float fs = 0.2249999940395355224609375;
    vec2 at = vec2(0.12999999523162841796875, -0.2619999945163726806640625);
    vec2 p = (q - at) / vec2(fs);
    col *= (1.0 - ((0.4199999868869781494140625 * exp(-dot((p - vec2(0.2199999988079071044921875, -0.0199999995529651641845703125)) * vec2(1.60000002384185791015625, 9.0), (p - vec2(0.2199999988079071044921875, -0.0199999995529651641845703125)) * vec2(1.60000002384185791015625, 9.0)))) * step(q.y, -0.20000000298023223876953125)));
    bool _5615 = abs(p.x - 0.1500000059604644775390625) < 0.75;
    bool _5621;
    if (_5615)
    {
        _5621 = p.y > (-0.100000001490116119384765625);
    }
    else
    {
        _5621 = _5615;
    }
    bool _5627;
    if (_5621)
    {
        _5627 = p.y < 1.14999997615814208984375;
    }
    else
    {
        _5627 = _5621;
    }
    if (_5627)
    {
        vec2 param_58 = vec2((p.x * 60.0) + (p.y * 24.0), p.y * 26.0);
        float fur = 0.0130000002682209014892578125 * (_noise(param_58) - 0.5);
        float px = AA / fs;
        float e = 0.01200000010430812835693359375;
        vec3 amb = vec3(0.4600000083446502685546875, 0.439999997615814208984375, 0.519999980926513671875);
        float _5667;
        float _5689;
        float _5717;
        for (int k = 0; k < 2; k++)
        {
            bool body = k == 1;
            if (body)
            {
                vec2 param_59 = p;
                float param_60 = T;
                float param_61 = fur;
                _5667 = foxD(param_59, param_60, param_61);
            }
            else
            {
                vec2 param_62 = p;
                float param_63 = T;
                _5667 = foxTail(param_62, param_63) + (fur * 1.60000002384185791015625);
            }
            float d_1 = _5667;
            if (body)
            {
                vec2 param_64 = p + vec2(e, 0.0);
                float param_65 = T;
                float param_66 = fur;
                _5689 = foxD(param_64, param_65, param_66);
            }
            else
            {
                vec2 param_67 = p + vec2(e, 0.0);
                float param_68 = T;
                _5689 = foxTail(param_67, param_68) + (fur * 1.60000002384185791015625);
            }
            float dx = _5689;
            if (body)
            {
                vec2 param_69 = p + vec2(0.0, e);
                float param_70 = T;
                float param_71 = fur;
                _5717 = foxD(param_69, param_70, param_71);
            }
            else
            {
                vec2 param_72 = p + vec2(0.0, e);
                float param_73 = T;
                _5717 = foxTail(param_72, param_73) + (fur * 1.60000002384185791015625);
            }
            float dy = _5717;
            float rnd = clamp(1.0 + (d_1 / 0.085000000894069671630859375), 0.0, 1.0);
            vec3 n = normalize(vec3((vec2(dx - d_1, dy - d_1) / vec2(e)) * rnd, 1.35000002384185791015625 - rnd));
            vec2 param_74 = p * vec2(26.0, 12.0);
            vec3 base = mix(vec3(0.4199999868869781494140625, 0.12999999523162841796875, 0.0500000007450580596923828125), vec3(0.86000001430511474609375, 0.36000001430511474609375, 0.119999997317790985107421875), vec3(0.3499999940395355224609375 + (0.64999997615814208984375 * _noise(param_74))));
            if (body)
            {
                float wh = max((smoothstep(-0.054999999701976776123046875, -0.115000002086162567138671875, p.x + (0.3499999940395355224609375 * (p.y - 0.550000011920928955078125))) * step(p.y, 0.699999988079071044921875)) * smoothstep(0.2199999988079071044921875, 0.4199999868869781494140625, p.y), (smoothstep(0.762000024318695068359375, 0.737999975681304931640625, p.y - (0.100000001490116119384765625 * (p.x + 0.12999999523162841796875))) * step(0.62000000476837158203125, p.y)) * step(p.x, -0.0900000035762786865234375));
                base = mix(base, vec3(0.87999999523162841796875, 0.86000001430511474609375, 0.839999973773956298828125), vec3(wh));
                base = mix(base, vec3(0.070000000298023223876953125, 0.0500000007450580596923828125, 0.0599999986588954925537109375), vec3(max(smoothstep(0.23999999463558197021484375, 0.119999997317790985107421875, p.y) * step(p.x, -0.004999999888241291046142578125), smoothstep(0.920000016689300537109375, 0.9700000286102294921875, p.y))));
            }
            else
            {
                vec2 param_75 = p * 40.0;
                base = mix(base, vec3(0.920000016689300537109375, 0.920000016689300537109375, 0.939999997615814208984375), vec3(smoothstep(0.4699999988079071044921875, 0.540000021457672119140625, p.x + (0.02999999932944774627685546875 * _noise(param_75)))));
            }
            float key = clamp(dot(n, vec3(-0.4580879509449005126953125, 0.814378559589385986328125, 0.3562906086444854736328125)), 0.0, 1.0);
            vec3 f = base * ((amb * 0.800000011920928955078125) + ((mix(li, vec3(1.0, 0.920000016689300537109375, 0.839999973773956298828125), vec3(0.60000002384185791015625)) * 1.0499999523162841796875) * key));
            f += (((((lo * 0.75) + vec3(0.180000007152557373046875)) * pow(1.0 - n.z, 2.2000000476837158203125)) * clamp((n.y * 0.800000011920928955078125) + 0.3499999940395355224609375, 0.0, 1.0)) * 0.75);
            col = mix(col, f, vec3(smoothstep(px, -px, d_1)));
        }
        float ey = length((p - vec2(-0.14200000464916229248046875, 0.785000026226043701171875)) * vec2(1.0, 1.5)) - 0.012500000186264514923095703125;
        float no = length(p - vec2(-0.3120000064373016357421875, 0.795000016689300537109375)) - 0.0170000009238719940185546875;
        col = mix(col, vec3(0.02999999932944774627685546875), vec3(smoothstep(px, -px, min(ey, no))));
        col += ((vec3(0.800000011920928955078125, 1.0, 0.89999997615814208984375) * exp((-dot(p - vec2(-0.14699999988079071044921875, 0.790000021457672119140625), p - vec2(-0.14699999988079071044921875, 0.790000021457672119140625))) / 2.2000000171829015016555786132812e-05)) * 0.800000011920928955078125);
    }
    vec3 param_76 = col;
    vec2 param_77 = q;
    float param_78 = T * 0.60000002384185791015625;
    vec3 param_79 = li;
    float param_80 = 0.449999988079071044921875;
    vec3 _5960 = snowFall(param_76, param_77, param_78, param_79, param_80);
    return _5960;
}

void shroom(inout vec3 col, vec2 q, vec2 at, float s, float seed, bool house, vec3 cap, vec3 haze, float hk, float T)
{
    vec2 p = (q - at) / vec2(s);
    bool _5973 = abs(p.x) > 0.75;
    bool _5980;
    if (!_5973)
    {
        _5980 = p.y < (-0.100000001490116119384765625);
    }
    else
    {
        _5980 = _5973;
    }
    bool _5987;
    if (!_5980)
    {
        _5987 = p.y > 1.35000002384185791015625;
    }
    else
    {
        _5987 = _5980;
    }
    if (_5987)
    {
        return;
    }
    float px = AA / s;
    vec2 param = vec2(seed, 1.0);
    float lean = (hash(param) - 0.5) * 0.100000001490116119384765625;
    p.x -= (lean * p.y);
    float _6012;
    if (house)
    {
        _6012 = (0.20499999821186065673828125 + (0.0599999986588954925537109375 * pow(1.0 - clamp(p.y / 0.62000000476837158203125, 0.0, 1.0), 2.0))) + (0.0199999995529651641845703125 * smoothstep(0.449999988079071044921875, 0.64999997615814208984375, p.y));
    }
    else
    {
        _6012 = 0.0599999986588954925537109375 + (0.02999999932944774627685546875 * pow(1.0 - clamp(p.y / 0.62000000476837158203125, 0.0, 1.0), 2.0));
    }
    float w = _6012;
    float st = max(abs(p.x) - w, max(-p.y, p.y - 0.660000026226043701171875));
    float sx = p.x / w;
    vec3 sc = mix(vec3(0.23999999463558197021484375, 0.189999997615814208984375, 0.20000000298023223876953125), vec3(0.86000001430511474609375, 0.7400000095367431640625, 0.579999983310699462890625), vec3(clamp((0.4000000059604644775390625 + (0.4199999868869781494140625 * sqrt(max(1.0 - (sx * sx), 0.0)))) - (0.2199999988079071044921875 * sx), 0.0, 1.0)));
    vec2 param_1 = vec2(asin(clamp(sx, -1.0, 1.0)) * 7.0, p.y * 2.599999904632568359375) + vec2(seed);
    float _6087 = fbm3(param_1);
    sc *= (0.7599999904632568359375 + (0.3400000035762786865234375 * _6087));
    sc *= (1.0 - (0.550000011920928955078125 * smoothstep(0.4199999868869781494140625, 0.63999998569488525390625, p.y)));
    col = mix(col, mix(sc * vec3(0.77499997615814208984375, 0.810000002384185791015625, 0.875), haze, vec3(hk)), vec3(smoothstep(px, -px, st)));
    if (house)
    {
        vec2 dp = p - vec2(-0.0350000001490116119384765625, 0.115000002086162567138671875);
        vec2 param_2 = dp;
        vec2 param_3 = vec2(0.06800000369548797607421875, 0.0949999988079071044921875);
        float door = min(box(param_2, param_3), length(dp - vec2(0.0, 0.0949999988079071044921875)) - 0.06800000369548797607421875);
        col = mix(col, mix(vec3(0.17000000178813934326171875, 0.0949999988079071044921875, 0.054999999701976776123046875), haze, vec3(hk)), vec3(smoothstep(px, -px, door - 0.0170000009238719940185546875)));
        float pl = smoothstep(0.0500000007450580596923828125, 0.1599999964237213134765625, fract(dp.x * 22.0));
        col = mix(col, mix(vec3(0.439999997615814208984375, 0.2199999988079071044921875, 0.100000001490116119384765625) * (0.550000011920928955078125 + (0.449999988079071044921875 * pl)), haze, vec3(hk)), vec3(smoothstep(px, -px, door)));
        col = mix(col, vec3(1.0, 0.7799999713897705078125, 0.37999999523162841796875), vec3(smoothstep(px, -px, length(dp - vec2(0.0, 0.085000000894069671630859375)) - 0.026000000536441802978515625)));
        col = mix(col, vec3(1.0, 0.800000011920928955078125, 0.4000000059604644775390625), vec3(smoothstep(px, -px, length(dp - vec2(0.0439999997615814208984375, 0.0)) - 0.0089999996125698089599609375)));
        for (int i = 0; i < 2; i++)
        {
            bvec2 _6218 = bvec2(i == 0);
            vec2 wp = p - vec2(_6218.x ? vec2(0.1180000007152557373046875, 0.3300000131130218505859375).x : vec2(-0.119999997317790985107421875, 0.4000000059604644775390625).x, _6218.y ? vec2(0.1180000007152557373046875, 0.3300000131130218505859375).y : vec2(-0.119999997317790985107421875, 0.4000000059604644775390625).y);
            float wd = length(wp) - 0.048000000417232513427734375;
            col = mix(col, mix(vec3(0.17000000178813934326171875, 0.0949999988079071044921875, 0.054999999701976776123046875), haze, vec3(hk)), vec3(smoothstep(px, -px, wd - 0.01400000043213367462158203125)));
            vec3 g = mix(vec3(1.0, 0.62000000476837158203125, 0.23999999463558197021484375), vec3(1.0, 0.87999999523162841796875, 0.579999983310699462890625), vec3(exp((-dot(wp, wp)) * 700.0)));
            col = mix(col, g, vec3(smoothstep(px, -px, max(wd, 0.0054999999701976776123046875 - min(abs(wp.x), abs(wp.y))))));
            col += ((vec3(0.300000011920928955078125, 0.19799999892711639404296875, 0.0900000035762786865234375) * exp((-max(wd, 0.0)) * 12.0)) * (1.0 - hk));
        }
        vec2 ch = p - vec2(0.23000000417232513427734375, 1.019999980926513671875);
        ch.x -= (0.100000001490116119384765625 * ch.y);
        vec2 param_4 = floor(ch * vec2(40.0, 60.0));
        vec2 param_5 = ch;
        vec2 param_6 = vec2(0.03599999845027923583984375, 0.12999999523162841796875);
        col = mix(col, mix(vec3(0.2599999904632568359375, 0.20000000298023223876953125, 0.20000000298023223876953125) * (0.699999988079071044921875 + (0.5 * hash(param_4))), haze, vec3(hk)), vec3(smoothstep(px, -px, box(param_5, param_6))));
        vec2 sm = p - vec2(0.24500000476837158203125, 1.14999997615814208984375);
        if (sm.y > 0.0)
        {
            float param_7 = (sm.x - (0.0500000007450580596923828125 * sin((sm.y * 14.0) - (T * 0.60000002384185791015625)))) - (sm.y * 0.300000011920928955078125);
            float param_8 = 0.02999999932944774627685546875 + (sm.y * 0.2800000011920928955078125);
            col = mix(col, haze * 1.35000002384185791015625, vec3((0.4199999868869781494140625 * gauss(param_7, param_8)) * smoothstep(0.20000000298023223876953125, 0.0, sm.y)));
        }
    }
    vec2 c = p - vec2(0.0, 0.60000002384185791015625);
    float R = house ? 0.579999983310699462890625 : 0.4000000059604644775390625;
    float Hc = house ? 0.519999980926513671875 : 0.36000001430511474609375;
    vec2 param_9 = c;
    vec2 param_10 = vec2(R * 0.939999997615814208984375, 0.0900000035762786865234375);
    float gl = ell(param_9, param_10);
    float ang = (c.x / max(0.100000001490116119384765625, 0.1599999964237213134765625 + abs(c.y))) * 9.0;
    vec3 gc = mix(vec3(0.23999999463558197021484375, 0.1599999964237213134765625, 0.17000000178813934326171875), vec3(0.87999999523162841796875, 0.660000026226043701171875, 0.439999997615814208984375), vec3(0.319999992847442626953125 + (0.319999992847442626953125 * smoothstep(0.100000001490116119384765625, 0.5, abs(fract(ang) - 0.5)))));
    gc += ((vec3(1.0, 0.660000026226043701171875, 0.300000011920928955078125) * (house ? 0.20000000298023223876953125 : 0.0500000007450580596923828125)) * exp((-abs(c.x)) * 5.0));
    if (c.y < 0.0199999995529651641845703125)
    {
        col = mix(col, mix(gc * 0.800000011920928955078125, haze, vec3(hk)), vec3(smoothstep(px, -px, gl)));
    }
    float rim = (0.02999999932944774627685546875 * sin((c.x * 9.0) + seed)) - (0.0350000001490116119384765625 * (1.0 - pow(abs(c.x) / R, 2.0)));
    float dm = max(length(c / vec2(R, Hc)) - 1.0, 0.0);
    float cd = max((length(c / vec2(R, Hc)) - 1.0) * Hc, rim - c.y);
    vec2 u = c / vec2(R, Hc);
    float nz = sqrt(max(1.0 - dot(u, u), 0.0));
    float key = clamp(dot(vec3(u, nz), vec3(-0.47351372241973876953125, 0.710270583629608154296875, 0.52086508274078369140625)), 0.0, 1.0);
    vec2 param_11 = (u * 6.0) + vec2(seed);
    float _6512 = fbm3(param_11);
    vec3 cc = (cap * (0.2800000011920928955078125 + (0.949999988079071044921875 * key))) * (0.839999973773956298828125 + (0.319999992847442626953125 * _6512));
    vec2 sv = vec2(atan(u.x, nz + 0.25) * 3.400000095367431640625, asin(clamp(u.y, -1.0, 1.0)) * 3.0) + vec2(seed);
    vec2 si = floor(sv);
    vec2 param_12 = si;
    vec2 sf = (fract(sv) - vec2(0.5)) - ((hash2(param_12) - vec2(0.5)) * 0.4199999868869781494140625);
    vec2 param_13 = si + vec2(4.0);
    float sr = 0.1500000059604644775390625 + (0.17000000178813934326171875 * hash(param_13));
    float sd = length(sf) - sr;
    float spx = px * 9.0;
    vec2 param_14 = si + vec2(8.0);
    cc = mix(cc, vec3(0.980000019073486328125, 0.920000016689300537109375, 0.819999992847442626953125) * (0.3400000035762786865234375 + (0.800000011920928955078125 * key)), vec3(smoothstep(spx, -spx, sd) * step(hash(param_14), 0.7799999713897705078125)));
    cc += ((vec3(0.16500000655651092529296875, 0.25499999523162841796875, 0.2849999964237213134765625) * pow(1.0 - nz, 3.0)) * smoothstep(-0.100000001490116119384765625, 0.800000011920928955078125, u.y));
    cc *= (0.62000000476837158203125 + (0.37999999523162841796875 * smoothstep(rim, rim + 0.0900000035762786865234375, c.y)));
    col = mix(col, mix(cc, haze, vec3(hk)), vec3(smoothstep(px, -px, cd)));
}

vec3 sShrooms(vec2 q, float T)
{
    vec2 g = (q - vec2(0.0199999995529651641845703125, 0.100000001490116119384765625)) * vec2(0.800000011920928955078125, 1.0499999523162841796875);
    float lit = exp((-dot(g, g)) * 4.599999904632568359375);
    vec3 col = mix(_1920.c0.xyz, _1920.c1.xyz, vec3(0.449999988079071044921875 + (0.550000011920928955078125 * lit))) + ((_1920.c2.xyz * lit) * 0.62000000476837158203125);
    vec2 param = (q * 3.0) + vec2(T * 0.0199999995529651641845703125);
    float _6662 = fbm3(param);
    col += (((_1920.c2.xyz * 0.14000000059604644775390625) * _6662) * lit);
    float ra = atan(q.x - 0.100000001490116119384765625, 0.800000011920928955078125 - q.y);
    vec2 param_1 = vec2(ra * 15.0, T * 0.0500000007450580596923828125);
    col += ((((mix(_1920.c2.xyz, vec3(0.800000011920928955078125, 1.0, 0.89999997615814208984375), vec3(0.4000000059604644775390625)) * 0.23999999463558197021484375) * smoothstep(0.519999980926513671875, 0.85000002384185791015625, _noise(param_1))) * smoothstep(-0.3499999940395355224609375, 0.449999988079071044921875, q.y)) * lit);
    bool low = q.y < (-0.2750000059604644775390625);
    int _6707 = low ? 4 : 0;
    for (int i = _6707; i < 4; i++)
    {
        float z = float(i) / 4.0;
        float cell = 0.10999999940395355224609375 + (0.1599999964237213134765625 * z);
        vec2 param_2 = vec2(q.x * 3.0, float(i));
        float gy = ((-0.12999999523162841796875) - (0.1500000059604644775390625 * z)) + (0.02999999932944774627685546875 * _noise(param_2));
        vec3 tc = mix(mix(_1920.c1.xyz, _1920.c2.xyz, vec3((0.5 * lit) + 0.100000001490116119384765625)), _1920.c0.xyz * 0.699999988079071044921875, vec3(pow(0.119999997317790985107421875 + (0.87999999523162841796875 * z), 0.800000011920928955078125)));
        float c = floor(q.x / cell);
        float tr = 1.0;
        for (int k = -1; k <= 1; k++)
        {
            float id = c + float(k);
            vec2 param_3 = vec2(id, 130.0 + float(i));
            vec2 h = hash2(param_3);
            float cx = ((id + 0.5) + ((h.y - 0.5) * 0.800000011920928955078125)) * cell;
            bool _6799 = h.x < 0.25;
            bool _6811;
            if (!_6799)
            {
                bool _6804 = i > 1;
                bool _6810;
                if (_6804)
                {
                    _6810 = abs(cx) < 0.4199999868869781494140625;
                }
                else
                {
                    _6810 = _6804;
                }
                _6811 = _6810;
            }
            else
            {
                _6811 = _6799;
            }
            if (_6811)
            {
                continue;
            }
            float yy = q.y - gy;
            float w = (0.008000000379979610443115234375 + (0.039999999105930328369140625 * z)) * (0.75 + (0.5 * h.x));
            w *= (1.0 + (1.2000000476837158203125 * exp((-max(yy, 0.0)) * 14.0)));
            vec2 param_4 = vec2(q.y * 30.0, id);
            tr = min(tr, abs(((q.x - cx) - (((h.y - 0.5) * 0.119999997317790985107421875) * yy)) - (0.006000000052154064178466796875 * sin((yy * 11.0) + (h.x * 20.0)))) - (w * (0.920000016689300537109375 + (0.1599999964237213134765625 * _noise(param_4)))));
        }
        vec2 param_5 = vec2(q.x * 90.0, float(i));
        float td = min(tr, (q.y - gy) - (0.006000000052154064178466796875 * _noise(param_5)));
        bool _6893 = td < 0.00200000009499490261077880859375;
        bool _6900;
        if (!_6893)
        {
            _6900 = q.y > 0.0500000007450580596923828125;
        }
        else
        {
            _6900 = _6893;
        }
        if (_6900)
        {
            vec2 param_6 = vec2(q.x * 60.0, q.y * 9.0) * (1.2000000476837158203125 - (0.60000002384185791015625 * z));
            float _6915 = fbm3(param_6);
            tc *= (0.800000011920928955078125 + (0.4000000059604644775390625 * _6915));
        }
        vec3 param_7 = col;
        vec3 param_8 = tc;
        float param_9 = td;
        lay(param_7, param_8, param_9);
        col = param_7;
        if (q.y > (0.07999999821186065673828125 - (0.0500000007450580596923828125 * z)))
        {
            vec2 param_10 = q;
            float param_11 = 0.60000002384185791015625 + float(i);
            vec2 l1 = rot(param_10, param_11) * (62.0 - (22.0 * z));
            vec2 param_12 = q;
            float param_13 = 1.89999997615814208984375 - float(i);
            vec2 l2 = rot(param_12, param_13) * (128.0 - (50.0 * z));
            vec2 param_14 = l1 * 0.699999988079071044921875;
            vec2 param_15 = (l1 * 0.699999988079071044921875) + vec2(8.0);
            l1 += (vec2(_noise(param_14), _noise(param_15)) * 1.60000002384185791015625);
            vec2 param_16 = (q * (6.0 - (2.5 * z))) + vec2(float(i) * 6.0);
            float _6991 = fbm3(param_16);
            vec2 param_17 = l1;
            vec2 param_18 = l2;
            float lv = (_6991 + (0.2599999904632568359375 * (_noise(param_17) - 0.5))) + (0.23999999463558197021484375 * (_noise(param_18) - 0.5));
            col = mix(col, tc * 0.89999997615814208984375, vec3(smoothstep(0.5, 0.560000002384185791015625, (lv + (((q.y - 0.36000001430511474609375) + (0.0500000007450580596923828125 * z)) * 2.2999999523162841796875)) + ((0.300000011920928955078125 * z) * smoothstep(0.300000011920928955078125, 0.89999997615814208984375, abs(q.x)))) * 0.949999988079071044921875));
        }
        if (abs((q.y - gy) - 0.0199999995529651641845703125) < 0.2199999988079071044921875)
        {
            float param_19 = (q.y - gy) - 0.0199999995529651641845703125;
            float param_20 = 0.0900000035762786865234375;
            vec2 param_21 = vec2((q.x * 3.0) - (T * 0.01400000043213367462158203125), (q.y * 7.0) + float(i));
            float _7076 = fbm3(param_21);
            col = mix(col, mix(_1920.c1.xyz, _1920.c2.xyz, vec3((0.85000002384185791015625 * lit) + 0.100000001490116119384765625)), vec3(((gauss(param_19, param_20) * 0.449999988079071044921875) * (1.0 - z)) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _7076))));
        }
    }
    vec3 red = vec3(0.800000011920928955078125, 0.1599999964237213134765625, 0.119999997317790985107421875);
    vec3 haze = mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.449999988079071044921875));
    vec3 param_22 = col;
    vec2 param_23 = q;
    vec2 param_24 = vec2(0.2150000035762786865234375, -0.17499999701976776123046875);
    float param_25 = 0.1500000059604644775390625;
    float param_26 = 5.0;
    bool param_27 = true;
    vec3 param_28 = vec3(0.660000026226043701171875, 0.3400000035762786865234375, 0.60000002384185791015625);
    vec3 param_29 = haze;
    float param_30 = 0.4199999868869781494140625;
    float param_31 = T;
    shroom(param_22, param_23, param_24, param_25, param_26, param_27, param_28, param_29, param_30, param_31);
    col = param_22;
    vec3 param_32 = col;
    vec2 param_33 = q;
    vec2 param_34 = vec2(-0.3300000131130218505859375, -0.194999992847442626953125);
    float param_35 = 0.185000002384185791015625;
    float param_36 = 3.0;
    bool param_37 = true;
    vec3 param_38 = vec3(0.839999973773956298828125, 0.4600000083446502685546875, 0.1599999964237213134765625);
    vec3 param_39 = haze;
    float param_40 = 0.2800000011920928955078125;
    float param_41 = T;
    shroom(param_32, param_33, param_34, param_35, param_36, param_37, param_38, param_39, param_40, param_41);
    col = param_32;
    float gy_1 = ((-0.2150000035762786865234375) + (0.02999999932944774627685546875 * sin((q.x * 3.099999904632568359375) + 1.0))) + (0.0500000007450580596923828125 * smoothstep(0.3499999940395355224609375, 0.949999988079071044921875, abs(q.x)));
    float dep = gy_1 - q.y;
    vec2 param_42 = vec2(q.x * 150.0, 2.0);
    vec2 param_43 = vec2(q.x * 40.0, 7.0);
    float tuft = (0.00999999977648258209228515625 * _noise(param_42)) * _noise(param_43);
    vec2 param_44 = vec2(q.x * 16.0, q.y * 34.0);
    float _7181 = fbm(param_44);
    vec3 ms = mix(vec3(0.0500000007450580596923828125, 0.10999999940395355224609375, 0.0900000035762786865234375), vec3(0.20000000298023223876953125, 0.3400000035762786865234375, 0.1599999964237213134765625), vec3(_7181)) * (0.5 + (0.85000002384185791015625 * lit));
    ms = mix(ms, _1920.c0.xyz * 0.800000011920928955078125, vec3(smoothstep(0.0500000007450580596923828125, 0.300000011920928955078125, dep) * 0.7200000286102294921875));
    float pc = 0.04500000178813934326171875 + ((0.12999999523162841796875 * sin((dep * 10.0) + 0.4000000059604644775390625)) * smoothstep(0.0, 0.20000000298023223876953125, dep));
    float pw = 0.01400000043213367462158203125 + (dep * 0.17000000178813934326171875);
    vec2 param_45 = q * 60.0;
    float pm = smoothstep(pw, pw * 0.7200000286102294921875, abs(q.x - pc) + (0.01200000010430812835693359375 * _noise(param_45))) * step(0.0, dep);
    vec2 cb = vec2((q.x - pc) / (0.100000001490116119384765625 + dep), 1.0 / (0.070000000298023223876953125 + dep)) * vec2(3.400000095367431640625, 1.2000000476837158203125);
    cb.x += (0.5 * mod(floor(cb.y), 2.0));
    vec2 cf = fract(cb) - vec2(0.5);
    float cob = smoothstep(0.5, 0.300000011920928955078125, length(cf * vec2(1.0, 0.949999988079071044921875)));
    vec2 param_46 = floor(cb);
    ms = mix(ms, mix(vec3(0.0900000035762786865234375, 0.07999999821186065673828125, 0.100000001490116119384765625), vec3(0.4199999868869781494140625, 0.3300000131130218505859375, 0.2700000107288360595703125) * (0.699999988079071044921875 + (0.5 * hash(param_46))), vec3(cob)) * (0.60000002384185791015625 + (0.60000002384185791015625 * lit)), vec3(pm * 0.89999997615814208984375));
    ms += (vec3(0.300000011920928955078125, 0.19799999892711639404296875, 0.0900000035762786865234375) * exp(-dot((q - vec2(0.0, -0.26499998569488525390625)) * vec2(3.2000000476837158203125, 9.0), (q - vec2(0.0, -0.26499998569488525390625)) * vec2(3.2000000476837158203125, 9.0))));
    vec3 param_47 = col;
    vec3 param_48 = ms;
    float param_49 = (-dep) - tuft;
    lay(param_47, param_48, param_49);
    col = param_47;
    vec3 param_50 = col;
    vec2 param_51 = q;
    vec2 param_52 = vec2(0.004999999888241291046142578125, -0.2619999945163726806640625);
    float param_53 = 0.3300000131130218505859375;
    float param_54 = 1.0;
    bool param_55 = true;
    vec3 param_56 = red;
    vec3 param_57 = haze;
    float param_58 = 0.0;
    float param_59 = T;
    shroom(param_50, param_51, param_52, param_53, param_54, param_55, param_56, param_57, param_58, param_59);
    col = param_50;
    for (int k_1 = -2; k_1 <= 2; k_1++)
    {
        float cell_1 = 0.0599999986588954925537109375;
        float id_1 = floor(q.x / cell_1) + float(k_1);
        vec2 param_60 = vec2(id_1, 177.0);
        vec2 h_1 = hash2(param_60);
        float edge = smoothstep(0.449999988079071044921875, 0.89999997615814208984375, abs((id_1 + 0.5) * cell_1));
        if (abs((id_1 + 0.5) * cell_1) < 0.4000000059604644775390625)
        {
            continue;
        }
        for (int j = 0; j < 3; j++)
        {
            float a = ((h_1.x - 0.5) * 1.60000002384185791015625) + ((float(j) - 1.0) * 0.800000011920928955078125);
            float H = (0.02999999932944774627685546875 + (0.0500000007450580596923828125 * h_1.y)) + ((0.1500000059604644775390625 * edge) * (0.60000002384185791015625 + (0.5 * h_1.y)));
            vec2 p = q - vec2((id_1 + 0.5) * cell_1, -0.50499999523162841796875);
            float v = p.y / H;
            if ((v < 0.0) || (v > 1.0))
            {
                continue;
            }
            float cx_1 = (((a * H) * v) * v) + ((0.0040000001899898052215576171875 * sin((T * 0.60000002384185791015625) + (h_1.x * 9.0))) * v);
            float leaf = (0.0240000002086162567138671875 * sin(v * 2.900000095367431640625)) * (0.449999988079071044921875 + (0.550000011920928955078125 * smoothstep(0.0, 0.699999988079071044921875, abs(sin((v * 38.0) + (abs(p.x - cx_1) * 130.0))))));
            col = mix(col, mix(_1920.c0.xyz * 0.5, vec3(0.07999999821186065673828125, 0.2199999988079071044921875, 0.17000000178813934326171875), vec3(v)), vec3(smoothstep(AA, -AA, abs(p.x - cx_1) - leaf)));
        }
    }
    for (int i_1 = 0; i_1 < 11; i_1++)
    {
        vec2 param_61 = vec2(float(i_1), 210.0);
        vec2 h_2 = hash2(param_61);
        float x = ((((float(i_1) / 10.0) - 0.5) * ASP) * 1.0499999523162841796875) + ((h_2.x - 0.5) * 0.0500000007450580596923828125);
        if (abs(x) < 0.189999997615814208984375)
        {
            continue;
        }
        float s = 0.04500000178813934326171875 + (0.054999999701976776123046875 * h_2.y);
        vec2 at = vec2(x, (-0.300000011920928955078125) - (0.12999999523162841796875 * h_2.x));
        float br = 0.699999988079071044921875 + (0.300000011920928955078125 * sin((T * 0.5) + (h_2.y * 20.0)));
        vec2 gp = (q - at) - vec2(0.0, s * 0.60000002384185791015625);
        col += ((vec3(0.054999999701976776123046875, 0.17599999904632568359375, 0.1870000064373016357421875) * br) * exp((-dot(gp, gp)) / ((s * s) * 0.89999997615814208984375)));
        vec3 param_62 = col;
        vec2 param_63 = q;
        vec2 param_64 = at;
        float param_65 = s;
        float param_66 = 20.0 + float(i_1);
        bool param_67 = false;
        vec3 param_68 = mix(vec3(0.20000000298023223876953125, 0.75, 0.819999992847442626953125), vec3(0.550000011920928955078125, 0.449999988079071044921875, 0.949999988079071044921875), vec3(h_2.x)) * (0.800000011920928955078125 + (0.5 * br));
        vec3 param_69 = haze;
        float param_70 = 0.0;
        float param_71 = T;
        shroom(param_62, param_63, param_64, param_65, param_66, param_67, param_68, param_69, param_70, param_71);
        col = param_62;
    }
    for (int i_2 = 0; i_2 < 26; i_2++)
    {
        float n = float(i_2);
        vec2 param_72 = vec2(n, 12.0);
        vec2 h_3 = hash2(param_72);
        vec2 p_1 = vec2(((h_3.x - 0.5) * ASP) + (0.0500000007450580596923828125 * sin((T * 0.14000000059604644775390625) + n)), ((-0.3400000035762786865234375) + (0.62000000476837158203125 * h_3.y)) + (0.02999999932944774627685546875 * sin((T * 0.189999997615814208984375) + (n * 1.7000000476837158203125))));
        float b = pow(0.5 + (0.5 * sin((T * (0.449999988079071044921875 + (0.4000000059604644775390625 * h_3.x))) + (n * 2.400000095367431640625))), 2.0);
        vec2 param_73 = vec2(n, 14.0);
        float r = 0.001000000047497451305389404296875 + (0.00120000005699694156646728515625 * hash(param_73));
        float d2 = dot(q - p_1, q - p_1);
        col += ((_1920.c3.xyz * b) * ((1.10000002384185791015625 * exp((-d2) / (r * r))) + (0.2599999904632568359375 * exp((-d2) / ((r * r) * 40.0)))));
    }
    return col;
}

void balloon(inout vec3 col, vec2 q, vec2 at, float r, float seed, vec2 sp, vec3 haze, float hk, float T)
{
    vec2 p = (q - at) / vec2(r);
    bool _7720 = abs(p.x) > 1.14999997615814208984375;
    bool _7727;
    if (!_7720)
    {
        _7727 = p.y > 1.10000002384185791015625;
    }
    else
    {
        _7727 = _7720;
    }
    bool _7735;
    if (!_7727)
    {
        _7735 = p.y < (-2.099999904632568359375);
    }
    else
    {
        _7735 = _7727;
    }
    if (_7735)
    {
        return;
    }
    float px = AA / r;
    float _7747;
    if (p.y > (-0.100000001490116119384765625))
    {
        _7747 = sqrt(max(1.0 - ((p.y * p.y) * ((p.y > 0.0) ? 1.0 : 0.60000002384185791015625)), 0.0));
    }
    else
    {
        _7747 = mix(0.20000000298023223876953125, 0.9969999790191650390625, smoothstep(-1.62000000476837158203125, -0.0199999995529651641845703125, p.y));
    }
    float w = _7747;
    float d = max(abs(p.x) - w, (-1.41999995708465576171875) - p.y);
    if (p.y > 0.0)
    {
        d = length(p) - 1.0;
    }
    float lon = asin(clamp(p.x / max(w, 0.001000000047497451305389404296875), -1.0, 1.0));
    float gore = ((lon + 1.57079994678497314453125) + seed) * 3.8197000026702880859375;
    float gi = floor(gore);
    float gf = fract(gore);
    vec2 param = vec2(seed, 3.0);
    float pal = hash(param);
    vec3 _7820;
    if (pal < 0.25)
    {
        _7820 = vec3(0.86000001430511474609375, 0.20000000298023223876953125, 0.1599999964237213134765625);
    }
    else
    {
        vec3 _7827;
        if (pal < 0.5)
        {
            _7827 = vec3(0.949999988079071044921875, 0.62000000476837158203125, 0.180000007152557373046875);
        }
        else
        {
            bvec3 _7837 = bvec3(pal < 0.75);
            _7827 = vec3(_7837.x ? vec3(0.1599999964237213134765625, 0.4600000083446502685546875, 0.660000026226043701171875).x : vec3(0.519999980926513671875, 0.23999999463558197021484375, 0.519999980926513671875).x, _7837.y ? vec3(0.1599999964237213134765625, 0.4600000083446502685546875, 0.660000026226043701171875).y : vec3(0.519999980926513671875, 0.23999999463558197021484375, 0.519999980926513671875).y, _7837.z ? vec3(0.1599999964237213134765625, 0.4600000083446502685546875, 0.660000026226043701171875).z : vec3(0.519999980926513671875, 0.23999999463558197021484375, 0.519999980926513671875).z);
        }
        _7820 = _7827;
    }
    vec3 a = _7820;
    bvec3 _7846 = bvec3(pal < 0.5);
    vec3 b = vec3(_7846.x ? vec3(0.980000019073486328125, 0.89999997615814208984375, 0.7400000095367431640625).x : vec3(0.959999978542327880859375, 0.7400000095367431640625, 0.4000000059604644775390625).x, _7846.y ? vec3(0.980000019073486328125, 0.89999997615814208984375, 0.7400000095367431640625).y : vec3(0.959999978542327880859375, 0.7400000095367431640625, 0.4000000059604644775390625).y, _7846.z ? vec3(0.980000019073486328125, 0.89999997615814208984375, 0.7400000095367431640625).z : vec3(0.959999978542327880859375, 0.7400000095367431640625, 0.4000000059604644775390625).z);
    bvec3 _7854 = bvec3(mod(gi, 2.0) < 0.5);
    vec3 f = vec3(_7854.x ? a.x : b.x, _7854.y ? a.y : b.y, _7854.z ? a.z : b.z);
    float band = p.y + (0.119999997317790985107421875 * abs(gf - 0.5));
    vec2 param_1 = vec2(seed, 9.0);
    f = mix(f, mix(a * 0.75, b, vec3(step(0.5, hash(param_1)))), vec3(smoothstep(px, -px, abs(band + 0.100000001490116119384765625) - 0.12999999523162841796875)));
    f = mix(f, b, vec3(smoothstep(px, -px, abs(abs(band + 0.100000001490116119384765625) - 0.16500000655651092529296875) - 0.01600000075995922088623046875)));
    float _7905;
    if (p.y > (-0.100000001490116119384765625))
    {
        _7905 = p.y;
    }
    else
    {
        _7905 = (-0.3499999940395355224609375) + (p.y * 0.25);
    }
    vec3 n = normalize(vec3(sin(lon), _7905, cos(lon)));
    n.x += ((gf - 0.5) * 0.300000011920928955078125);
    vec2 ld = normalize(sp - at);
    float dif = clamp(dot(normalize(n), normalize(vec3(ld * 1.10000002384185791015625, 0.4199999868869781494140625))), 0.0, 1.0);
    vec3 lit = f * ((mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.449999988079071044921875)) * 0.800000011920928955078125) + ((mix(_1920.c3.xyz, vec3(1.0), vec3(0.449999988079071044921875)) * 1.0499999523162841796875) * dif));
    lit *= (0.86000001430511474609375 + (0.14000000059604644775390625 * smoothstep(0.0, 0.100000001490116119384765625, min(gf, 1.0 - gf))));
    float bn = smoothstep(0.75, 1.0, sin((T * 0.4199999868869781494140625) + (seed * 5.0)));
    lit += ((((vec3(1.0, 0.550000011920928955078125, 0.20000000298023223876953125) * f) * bn) * exp((-(p.y + 1.41999995708465576171875)) * 1.89999997615814208984375)) * 0.89999997615814208984375);
    lit += (((_1920.c3.xyz * 0.2199999988079071044921875) * pow(1.0 - max(cos(lon), 0.0), 3.0)) * step(0.0, p.x * ld.x));
    col = mix(col, mix(lit, haze, vec3(hk)), vec3(smoothstep(px, -px, d)));
    float ry = clamp(((-1.41999995708465576171875) - p.y) / 0.300000011920928955078125, 0.0, 1.0);
    float rp = abs(abs(p.x) - mix(0.189999997615814208984375, 0.125, ry)) - 0.007000000216066837310791015625;
    bool _8049 = p.y < (-1.39999997615814208984375);
    bool _8056;
    if (_8049)
    {
        _8056 = p.y > (-1.7400000095367431640625);
    }
    else
    {
        _8056 = _8049;
    }
    if (_8056)
    {
        col = mix(col, mix(_1920.c0.xyz, haze, vec3(hk)), vec3(smoothstep(px, -px, rp) * 0.800000011920928955078125));
    }
    col += ((vec3(1.0, 0.7200000286102294921875, 0.3499999940395355224609375) * bn) * exp(-dot((p - vec2(0.0, -1.519999980926513671875)) * vec2(16.0, 7.0), (p - vec2(0.0, -1.519999980926513671875)) * vec2(16.0, 7.0))));
    vec2 param_2 = p - vec2(0.0, -1.7999999523162841796875);
    vec2 param_3 = vec2(0.125, 0.085000000894069671630859375);
    float bk = box(param_2, param_3) - 0.01200000010430812835693359375;
    vec3 wk = mix(vec3(0.23999999463558197021484375, 0.12999999523162841796875, 0.070000000298023223876953125), vec3(0.7200000286102294921875, 0.439999997615814208984375, 0.2199999988079071044921875), vec3(clamp(0.5 + ((p.x * ld.x) * 4.0), 0.0, 1.0))) * (0.75 + (0.25 * step(0.5, fract((p.x * 26.0) + (0.5 * step(0.5, fract(p.y * 18.0)))))));
    col = mix(col, mix(wk, haze, vec3(hk)), vec3(smoothstep(px, -px, bk)));
}

vec3 sBalloons(vec2 q, float T)
{
    vec2 sp = vec2(-0.4000000059604644775390625, 0.054999999701976776123046875);
    float d = length(q - sp);
    float y = q.y + 0.039999999105930328369140625;
    int st = 0;
    for (int i = 5; i > 0; i--)
    {
        float z = float(i) / 5.0;
        float base = ((-0.0900000035762786865234375) - ((0.300000011920928955078125 * z) * z)) - (0.0500000007450580596923828125 * z);
        float a = 0.20999999344348907470703125 - (0.0900000035762786865234375 * z);
        if (q.y > (base + (a * 1.2000000476837158203125)))
        {
            continue;
        }
        float vly = mix(1.0, 0.4000000059604644775390625 + (0.75 * smoothstep(0.0, 0.800000011920928955078125, abs(q.x - 0.119999997317790985107421875))), z);
        float param = q.x;
        float param_1 = 61.0 + (float(i) * 3.0);
        float param_2 = 1.5 + (0.3499999940395355224609375 * float(i));
        float param_3 = a;
        float _8222 = peaks(param, param_1, param_2, param_3);
        if (q.y < ((base + (_8222 * vly)) - 0.0030000000260770320892333984375))
        {
            st = i;
            break;
        }
    }
    vec2 param_4 = vec2(q.x * 5.0, 3.0);
    float g = ((-0.4050000011920928955078125) + (0.100000001490116119384765625 * smoothstep(0.1500000059604644775390625, 0.949999988079071044921875, abs(q.x - 0.100000001490116119384765625)))) + (0.0199999995529651641845703125 * _noise(param_4));
    if (q.y < (((g + 0.014999999664723873138427734375) + 0.015399999916553497314453125) - 0.0040000001899898052215576171875))
    {
        st = 6;
    }
    vec3 col = mix(_1920.c3.xyz, _1920.c2.xyz, vec3(smoothstep(0.0, 0.2800000011920928955078125, y)));
    if (st == 0)
    {
        col = mix(col, _1920.c1.xyz, vec3(smoothstep(0.180000007152557373046875, 0.62000000476837158203125, y)));
        col = min(col + (_1920.c3.xyz * ((0.439999997615814208984375 * exp((-d) * 4.599999904632568359375)) + (0.1599999964237213134765625 * exp((-d) * 1.60000002384185791015625)))), vec3(1.0, 0.89999997615814208984375, 0.7599999904632568359375));
        vec2 param_5 = vec2((q.x * 1.7000000476837158203125) - (T * 0.0040000001899898052215576171875), (q.y * 6.0) + 7.0);
        float _8316 = fbm(param_5);
        float cn = _8316;
        vec2 param_6 = vec2(((q.x * 1.7000000476837158203125) - (T * 0.0040000001899898052215576171875)) - 0.0500000007450580596923828125, (q.y * 6.0) + 6.7399997711181640625);
        float _8332 = fbm(param_6);
        float cu = _8332;
        col = mix(col, mix(mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.699999988079071044921875)), mix(_1920.c3.xyz, vec3(1.0), vec3(0.25)), vec3(clamp(0.550000011920928955078125 + ((cn - cu) * 3.5), 0.0, 1.0))), vec3((smoothstep(0.4600000083446502685546875, 0.7400000095367431640625, cn) * 0.550000011920928955078125) * smoothstep(0.0199999995529651641845703125, 0.20000000298023223876953125, y)));
        col = mix(col, vec3(1.17999994754791259765625, 1.10000002384185791015625, 0.949999988079071044921875), vec3(smoothstep(0.03599999845027923583984375, 0.032999999821186065673828125, d)));
    }
    vec3 haze = mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.60000002384185791015625));
    vec3 param_7 = col;
    vec2 param_8 = q;
    vec2 param_9 = vec2(0.0199999995529651641845703125 + (0.00999999977648258209228515625 * sin(T * 0.0500000007450580596923828125)), 0.119999997317790985107421875 + (0.008000000379979610443115234375 * sin(T * 0.10999999940395355224609375)));
    float param_10 = 0.0199999995529651641845703125;
    float param_11 = 4.0;
    vec2 param_12 = sp;
    vec3 param_13 = haze;
    float param_14 = 0.550000011920928955078125;
    float param_15 = T;
    balloon(param_7, param_8, param_9, param_10, param_11, param_12, param_13, param_14, param_15);
    col = param_7;
    vec3 param_16 = col;
    vec2 param_17 = q;
    vec2 param_18 = vec2(0.62000000476837158203125, 0.1500000059604644775390625 + (0.006000000052154064178466796875 * sin((T * 0.100000001490116119384765625) + 2.0)));
    float param_19 = 0.0170000009238719940185546875;
    float param_20 = 7.0;
    vec2 param_21 = sp;
    vec3 param_22 = haze;
    float param_23 = 0.60000002384185791015625;
    float param_24 = T;
    balloon(param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24);
    col = param_16;
    vec3 param_25 = col;
    vec2 param_26 = q;
    vec2 param_27 = vec2(-0.1599999964237213134765625, 0.20499999821186065673828125 + (0.006000000052154064178466796875 * sin((T * 0.0900000035762786865234375) + 1.0)));
    float param_28 = 0.014999999664723873138427734375;
    float param_29 = 11.0;
    vec2 param_30 = sp;
    vec3 param_31 = haze;
    float param_32 = 0.60000002384185791015625;
    float param_33 = T;
    balloon(param_25, param_26, param_27, param_28, param_29, param_30, param_31, param_32, param_33);
    col = param_25;
    for (int i_1 = st; i_1 < 6; i_1++)
    {
        float z_1 = float(i_1) / 5.0;
        float f = 1.5 + (0.3499999940395355224609375 * float(i_1));
        float a_1 = 0.20999999344348907470703125 - (0.0900000035762786865234375 * z_1);
        float base_1 = ((-0.0900000035762786865234375) - ((0.300000011920928955078125 * z_1) * z_1)) - (0.0500000007450580596923828125 * z_1);
        float vly_1 = mix(1.0, 0.4000000059604644775390625 + (0.75 * smoothstep(0.0, 0.800000011920928955078125, abs(q.x - 0.119999997317790985107421875))), z_1);
        float param_34 = q.x;
        float param_35 = 61.0 + (float(i_1) * 3.0);
        float param_36 = f;
        float param_37 = a_1;
        float _8507 = peaks(param_34, param_35, param_36, param_37);
        float h = base_1 + (_8507 * vly_1);
        float param_38 = q.x - 0.00999999977648258209228515625;
        float param_39 = 61.0 + (float(i_1) * 3.0);
        float param_40 = f;
        float param_41 = a_1;
        float _8526 = peaks(param_38, param_39, param_40, param_41);
        float h2 = base_1 + (_8526 * vly_1);
        if (q.y < (h + 0.00999999977648258209228515625))
        {
            float dep = h - q.y;
            vec2 param_42 = vec2(q.x * (17.0 - (5.0 * z_1)), q.y * 17.0) + vec2(float(i_1));
            float rk = rockTex(param_42);
            vec2 param_43 = vec2((q.x * (17.0 - (5.0 * z_1))) - 0.119999997317790985107421875, (q.y * 17.0) + 0.07999999821186065673828125) + vec2(float(i_1));
            float rk2 = rockTex(param_43);
            float sl = clamp((0.4199999868869781494140625 + ((h - h2) * 24.0)) + (((rk - rk2) * 2.400000095367431640625) * z_1), 0.0, 1.0);
            vec3 sh = mix(mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.550000011920928955078125)), mix(_1920.c0.xyz, vec3(0.039999999105930328369140625, 0.119999997317790985107421875, 0.119999997317790985107421875), vec3(0.699999988079071044921875)), vec3(z_1));
            vec3 li = mix(mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.5)), vec3(0.4199999868869781494140625, 0.4199999868869781494140625, 0.2199999988079071044921875), vec3(z_1 * 0.85000002384185791015625));
            vec3 m = mix(sh, li, vec3((sl * sl) * (0.64999997615814208984375 + (0.699999988079071044921875 * rk))));
            m = mix(m, haze, vec3((0.62000000476837158203125 - (0.519999980926513671875 * z_1)) * 0.75));
            m = mix(m, mix(haze, _1920.c3.xyz, vec3(0.3499999940395355224609375 * exp((-d) * 2.0))), vec3(smoothstep(base_1 + 0.054999999701976776123046875, base_1 - 0.0500000007450580596923828125, q.y) * (0.89999997615814208984375 - (0.4199999868869781494140625 * z_1))));
            vec3 param_44 = col;
            vec3 param_45 = m;
            float param_46 = q.y - h;
            lay(param_44, param_45, param_46);
            col = param_44;
        }
        if (abs((q.y - base_1) - 0.014999999664723873138427734375) > 0.14000000059604644775390625)
        {
            if (i_1 != 2)
            {
                continue;
            }
        }
        else
        {
            vec2 param_47 = vec2(((q.x * 2.599999904632568359375) - ((T * 0.01200000010430812835693359375) * (1.0 + z_1))) + (float(i_1) * 5.0), (q.y * 9.0) + (float(i_1) * 2.0));
            float _8718 = fbm(param_47);
            float ms = _8718;
            float param_48 = (q.y - base_1) - 0.014999999664723873138427734375;
            float param_49 = 0.054999999701976776123046875;
            col = mix(col, mix(haze, vec3(1.0, 0.920000016689300537109375, 0.819999992847442626953125), vec3(0.25)), vec3(((smoothstep(0.4000000059604644775390625, 0.7799999713897705078125, ms) * gauss(param_48, param_49)) * 0.62000000476837158203125) * (1.0 - (0.550000011920928955078125 * z_1))));
        }
        if (i_1 == 2)
        {
            vec3 param_50 = col;
            vec2 param_51 = q;
            vec2 param_52 = vec2(0.36000001430511474609375 + (0.01200000010430812835693359375 * sin(T * 0.039999999105930328369140625)), 0.07500000298023223876953125 + (0.00999999977648258209228515625 * sin((T * 0.07999999821186065673828125) + 1.0)));
            float param_53 = 0.039999999105930328369140625;
            float param_54 = 2.0;
            vec2 param_55 = sp;
            vec3 param_56 = haze;
            float param_57 = 0.319999992847442626953125;
            float param_58 = T;
            balloon(param_50, param_51, param_52, param_53, param_54, param_55, param_56, param_57, param_58);
            col = param_50;
            vec3 param_59 = col;
            vec2 param_60 = q;
            vec2 param_61 = vec2(-0.62000000476837158203125, 0.1500000059604644775390625 + (0.00999999977648258209228515625 * sin((T * 0.070000000298023223876953125) + 3.0)));
            float param_62 = 0.03599999845027923583984375;
            float param_63 = 17.0;
            vec2 param_64 = sp;
            vec3 param_65 = haze;
            float param_66 = 0.3400000035762786865234375;
            float param_67 = T;
            balloon(param_59, param_60, param_61, param_62, param_63, param_64, param_65, param_66, param_67);
            col = param_59;
        }
    }
    vec3 tc = mix(_1920.c0.xyz * 0.75, vec3(0.0500000007450580596923828125, 0.07999999821186065673828125, 0.070000000298023223876953125), vec3(0.5));
    for (int i_2 = 0; i_2 < 4; i_2++)
    {
        float z_2 = float(i_2) / 3.0;
        float H = 0.070000000298023223876953125 + (0.04500000178813934326171875 * z_2);
        vec2 param_68 = vec2(q.x * 6.0, float(i_2));
        float gg = ((g + 0.014999999664723873138427734375) - (0.0500000007450580596923828125 * float(i_2))) + (0.01200000010430812835693359375 * _noise(param_68));
        if (q.y > (gg + (H * 1.2000000476837158203125)))
        {
            continue;
        }
        bool _8852 = i_2 < 3;
        bool _8866;
        if (_8852)
        {
            _8866 = q.y < ((((gg - 0.0500000007450580596923828125) - 0.01200000010430812835693359375) + ((H + 0.014999999664723873138427734375) * 0.2199999988079071044921875)) - 0.0040000001899898052215576171875);
        }
        else
        {
            _8866 = _8852;
        }
        if (_8866)
        {
            continue;
        }
        vec2 param_69 = q;
        float param_70 = gg;
        float param_71 = H * 0.3400000035762786865234375;
        float param_72 = H;
        float param_73 = 71.0 + float(i_2);
        float d1 = spruceRow(param_69, param_70, param_71, param_72, param_73);
        vec2 param_74 = q + vec2(0.001599999959580600261688232421875, -0.002199999988079071044921875);
        float param_75 = gg;
        float param_76 = H * 0.3400000035762786865234375;
        float param_77 = H;
        float param_78 = 71.0 + float(i_2);
        float up = spruceRow(param_74, param_75, param_76, param_77, param_78);
        vec3 t2 = mix(mix(tc * 1.5, haze, vec3(0.300000011920928955078125)), tc * 0.800000011920928955078125, vec3(z_2));
        t2 += (((vec3(0.2249999940395355224609375, 0.162000000476837158203125, 0.0900000035762786865234375) * smoothstep(-0.0005000000237487256526947021484375, 0.0030000000260770320892333984375, up)) * (1.0 - (0.449999988079071044921875 * z_2))) * exp((-abs(q.x - sp.x)) * 0.89999997615814208984375));
        vec2 param_79 = vec2((q.x * 4.0) - (T * 0.0199999995529651641845703125), (q.y * 9.0) + float(i_2));
        float _8962 = fbm3(param_79);
        t2 = mix(t2, haze, vec3(((0.550000011920928955078125 * smoothstep(gg + 0.0500000007450580596923828125, gg - 0.0199999995529651641845703125, q.y)) * _8962) * (1.0 - (0.5 * z_2))));
        vec3 param_80 = col;
        vec3 param_81 = t2;
        float param_82 = min(d1, (q.y - gg) - (H * 0.2199999988079071044921875));
        lay(param_80, param_81, param_82);
        col = param_80;
    }
    vec3 param_83 = col;
    vec2 param_84 = q;
    vec2 param_85 = vec2((-0.185000002384185791015625) + (0.01400000043213367462158203125 * sin(T * 0.0350000001490116119384765625)), 0.054999999701976776123046875 + (0.01400000043213367462158203125 * sin(T * 0.0599999986588954925537109375)));
    float param_86 = 0.07400000095367431640625;
    float param_87 = 1.0;
    vec2 param_88 = sp;
    vec3 param_89 = haze;
    float param_90 = 0.100000001490116119384765625;
    float param_91 = T;
    balloon(param_83, param_84, param_85, param_86, param_87, param_88, param_89, param_90, param_91);
    col = param_83;
    vec3 param_92 = col;
    vec2 param_93 = q;
    vec2 param_94 = vec2(0.589999973773956298828125 + (0.01600000075995922088623046875 * sin((T * 0.02999999932944774627685546875) + 1.0)), 0.2249999940395355224609375 + (0.01600000075995922088623046875 * sin((T * 0.0500000007450580596923828125) + 2.0)));
    float param_95 = 0.1180000007152557373046875;
    float param_96 = 6.0;
    vec2 param_97 = sp;
    vec3 param_98 = haze;
    float param_99 = 0.0199999995529651641845703125;
    float param_100 = T;
    balloon(param_92, param_93, param_94, param_95, param_96, param_97, param_98, param_99, param_100);
    col = param_92;
    vec3 param_101 = col;
    vec2 param_102 = q;
    float param_103 = T;
    vec2 param_104 = vec2(-0.3499999940395355224609375, 0.2800000011920928955078125);
    vec3 param_105 = _1920.c1.xyz * 0.800000011920928955078125;
    vec3 _9059 = birds(param_101, param_102, param_103, param_104, param_105);
    return _9059;
}

vec3 sLighthouse(vec2 q, float T)
{
    float hz = -0.100000001490116119384765625;
    vec2 L = vec2(-0.300000011920928955078125, 0.23199999332427978515625);
    vec2 mp = vec2(0.4199999868869781494140625, 0.2700000107288360595703125);
    float y = q.y - hz;
    vec3 col = mix(_1920.c3.xyz * 0.85000002384185791015625, _1920.c2.xyz, vec3(smoothstep(0.0, 0.12999999523162841796875, y)));
    col = mix(col, _1920.c1.xyz, vec3(smoothstep(0.0599999986588954925537109375, 0.36000001430511474609375, y)));
    col = mix(col, _1920.c0.xyz, vec3(smoothstep(0.2800000011920928955078125, 0.7200000286102294921875, y)));
    vec2 param = q;
    float param_1 = T;
    col += ((starField(param, param_1) * smoothstep(0.100000001490116119384765625, 0.3499999940395355224609375, y)) * 0.85000002384185791015625);
    vec3 param_2 = col;
    vec2 param_3 = q - mp;
    float param_4 = 0.03599999845027923583984375;
    vec3 param_5 = vec3(0.939999997615814208984375, 0.949999988079071044921875, 1.0);
    vec3 _9121 = moonAt(param_2, param_3, param_4, param_5);
    col = _9121;
    vec2 u = vec2((q.x * 1.7000000476837158203125) + (T * 0.006000000052154064178466796875), q.y * 3.599999904632568359375);
    float cn = 0.0;
    float cu = 0.0;
    if (q.y > hz)
    {
        vec2 param_6 = u + vec2(11.0);
        float _9145 = fbm(param_6);
        cn = _9145;
        vec2 param_7 = (u + vec2(11.0)) + (normalize(mp - q) * 0.100000001490116119384765625);
        float _9156 = fbm(param_7);
        cu = _9156;
    }
    float param_8 = y - 0.1599999964237213134765625;
    float param_9 = 0.119999997317790985107421875;
    float cm = smoothstep(0.439999997615814208984375, 0.660000026226043701171875, (cn + (0.100000001490116119384765625 * gauss(param_8, param_9))) - 0.0500000007450580596923828125);
    vec3 cc = mix(mix(_1920.c1.xyz, _1920.c0.xyz, vec3(0.25)), mix(_1920.c2.xyz, vec3(0.86000001430511474609375, 0.87999999523162841796875, 1.0), vec3(0.300000011920928955078125)), vec3(clamp(0.36000001430511474609375 + ((cn - cu) * 4.19999980926513671875), 0.0, 1.0)));
    col = mix(col, cc, vec3((cm * 0.86000001430511474609375) * smoothstep(0.0, 0.0500000007450580596923828125, y)));
    float a = T * 0.3400000035762786865234375;
    float bx = sin(a);
    float fr = cos(a);
    for (int k = 0; k < 2; k++)
    {
        float s = (k == 0) ? 1.0 : (-1.0);
        vec2 r = q - L;
        float al = r.x * sign(bx * s);
        float len = abs(bx) + 0.0199999995529651641845703125;
        float wd = 0.006000000052154064178466796875 + ((max(al, 0.0) * 0.104999996721744537353515625) / len);
        float bm = ((exp(-pow((r.y + (al * 0.04500000178813934326171875)) / wd, 2.0)) * smoothstep(0.0, 0.0199999995529651641845703125, al)) * exp(((-al) * 1.35000002384185791015625) / len)) * len;
        vec2 param_10 = vec2((al * 5.0) - (T * 0.0500000007450580596923828125), r.y * 14.0);
        float _9282 = fbm3(param_10);
        col += (((vec3(1.0, 0.86000001430511474609375, 0.579999983310699462890625) * bm) * 0.62000000476837158203125) * (0.7200000286102294921875 + (0.449999988079071044921875 * _9282)));
    }
    bool _9293 = q.y < hz;
    bool _9299;
    if (_9293)
    {
        _9299 = q.x > (-0.0199999995529651641845703125);
    }
    else
    {
        _9299 = _9293;
    }
    if (_9299)
    {
        float dep = hz - q.y;
        float per = 1.0 / (0.0350000001490116119384765625 + dep);
        vec2 w = vec2(q.x * (1.60000002384185791015625 + (per * 0.4199999868869781494140625)), per * 2.7000000476837158203125);
        vec2 param_11 = w + vec2(T * 0.100000001490116119384765625, T * 0.2599999904632568359375);
        float _9330 = fbm(param_11);
        float n = _9330;
        vec2 param_12 = w + vec2(T * 0.100000001490116119384765625, (T * 0.2599999904632568359375) + 0.14000000059604644775390625);
        float _9341 = fbm(param_12);
        float n2 = _9341;
        float slope = (n - n2) * 5.0;
        vec3 sky = mix(mix(_1920.c3.xyz * 0.800000011920928955078125, _1920.c2.xyz, vec3(0.4000000059604644775390625)), _1920.c1.xyz, vec3(clamp((0.3499999940395355224609375 + (dep * 2.0)) - (slope * 0.60000002384185791015625), 0.0, 1.0)));
        vec3 sea = mix(_1920.c0.xyz * 1.2000000476837158203125, sky, vec3(clamp((0.3400000035762786865234375 + (slope * 0.550000011920928955078125)) + (0.3499999940395355224609375 * exp((-dep) * 14.0)), 0.0, 1.0)));
        float param_13 = (q.x - mp.x) + ((n - 0.5) * 0.25);
        float param_14 = 0.0500000007450580596923828125 + (dep * 0.300000011920928955078125);
        float gl = gauss(param_13, param_14);
        sea += (((vec3(0.86000001430511474609375, 0.89999997615814208984375, 1.0) * gl) * smoothstep(0.0199999995529651641845703125, 0.550000011920928955078125, slope)) * 0.75);
        float param_15 = ((q.x - L.x) - 0.0199999995529651641845703125) + ((n - 0.5) * 0.300000011920928955078125);
        float param_16 = 0.0350000001490116119384765625 + (dep * 0.119999997317790985107421875);
        sea += (((vec3(0.4199999868869781494140625, 0.2772000133991241455078125, 0.12600000202655792236328125) * gauss(param_15, param_16)) * smoothstep(-0.100000001490116119384765625, 0.5, slope)) * exp((-dep) * 5.0));
        vec2 param_17 = w * 5.0;
        float _9449 = fbm3(param_17);
        sea = mix(sea, vec3(0.7200000286102294921875, 0.800000011920928955078125, 0.89999997615814208984375), vec3(((smoothstep(0.60000002384185791015625, 0.7400000095367431640625, n) * smoothstep(0.3499999940395355224609375, 0.699999988079071044921875, _9449)) * 0.4199999868869781494140625) * smoothstep(0.0199999995529651641845703125, 0.100000001490116119384765625, dep)));
        col = sea;
    }
    vec2 param_18 = vec2(q.x * 9.0, 4.0);
    float fh = hz + ((0.04500000178813934326171875 * smoothstep(0.300000011920928955078125, 0.949999988079071044921875, q.x)) * (0.60000002384185791015625 + (0.800000011920928955078125 * _noise(param_18))));
    if (q.y > hz)
    {
        vec3 param_19 = col;
        vec3 param_20 = mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.4000000059604644775390625));
        float param_21 = q.y - fh;
        lay(param_19, param_20, param_21);
        col = param_19;
    }
    vec2 param_22 = vec2(q.x * 18.0, 2.0);
    float top = (((-0.04500000178813934326171875) - ((0.100000001490116119384765625 * smoothstep(-0.300000011920928955078125, 0.100000001490116119384765625, q.x)) * smoothstep(-0.300000011920928955078125, 0.100000001490116119384765625, q.x))) + (0.0350000001490116119384765625 * smoothstep(-0.449999988079071044921875, -0.949999988079071044921875, q.x))) + (0.01200000010430812835693359375 * _noise(param_22));
    vec2 param_23 = vec2(q.y * 13.0, 6.0);
    vec2 param_24 = vec2(q.y * 44.0, 8.0);
    float edge = ((0.04500000178813934326171875 + (0.02999999932944774627685546875 * (_noise(param_23) - 0.5))) + (0.017999999225139617919921875 * (_noise(param_24) - 0.5))) - ((q.y + 0.100000001490116119384765625) * 0.4199999868869781494140625);
    float cl = max(q.y - top, q.x - edge);
    float rk = 0.5;
    float rk2 = 0.5;
    if (cl < 0.006000000052154064178466796875)
    {
        vec2 param_25 = (q * vec2(12.0, 10.0)) + vec2(3.0);
        rk = rockTex(param_25);
        vec2 param_26 = ((q + vec2(0.007000000216066837310791015625, 0.006000000052154064178466796875)) * vec2(12.0, 10.0)) + vec2(3.0);
        rk2 = rockTex(param_26);
    }
    float dp = top - q.y;
    float li = clamp((0.319999992847442626953125 + ((rk - rk2) * 4.19999980926513671875)) + (0.5 * exp((q.x - edge) * 22.0)), 0.0, 1.0);
    vec3 rc = mix(_1920.c0.xyz * 0.75, mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.550000011920928955078125)) * 1.0499999523162841796875, vec3(li)) * (0.449999988079071044921875 + (0.949999988079071044921875 * rk));
    vec2 param_27 = q * 7.0;
    vec2 param_28 = vec2(q.x * 3.0, ((q.y + (0.100000001490116119384765625 * q.x)) * 46.0) + (4.0 * _noise(param_27)));
    rc *= (0.800000011920928955078125 + (0.3400000035762786865234375 * smoothstep(0.25, 0.75, _noise(param_28))));
    rc = mix(rc, rc * vec3(1.17999994754791259765625, 1.019999980926513671875, 0.839999973773956298828125), vec3(0.60000002384185791015625));
    vec2 param_29 = vec2(q.x * 42.0, q.y * 85.0);
    float _9663 = fbm(param_29);
    vec3 gr = mix(vec3(0.04500000178813934326171875, 0.07500000298023223876953125, 0.07500000298023223876953125), vec3(0.20000000298023223876953125, 0.25, 0.17000000178813934326171875), vec3(_9663));
    vec2 param_30 = q * 26.0;
    rc = mix(rc, gr, vec3(smoothstep(0.04500000178813934326171875, 0.0, dp + (0.02999999932944774627685546875 * (_noise(param_30) - 0.5)))));
    rc += (vec3(0.300000011920928955078125, 0.19799999892711639404296875, 0.0900000035762786865234375) * exp(-dot((q - vec2(-0.4199999868869781494140625, -0.04500000178813934326171875)) * vec2(6.0, 17.0), (q - vec2(-0.4199999868869781494140625, -0.04500000178813934326171875)) * vec2(6.0, 17.0))));
    vec2 param_31 = vec2(q.x * 160.0, 1.0);
    vec3 param_32 = col;
    vec3 param_33 = rc;
    float param_34 = cl - ((0.0040000001899898052215576171875 * _noise(param_31)) * step(dp, 0.0199999995529651641845703125));
    lay(param_32, param_33, param_34);
    col = param_32;
    float sw = 0.5 + (0.5 * sin((T * 0.550000011920928955078125) + (q.x * 5.0)));
    float sy = (-0.23499999940395355224609375) - (0.100000001490116119384765625 * smoothstep(0.0, 0.300000011920928955078125, q.x - 0.0));
    vec2 fp = vec2(q.x - edge, q.y + 0.300000011920928955078125);
    float param_35 = fp.x - 0.01200000010430812835693359375;
    float param_36 = 0.0280000008642673492431640625 + (0.0199999995529651641845703125 * sw);
    vec2 param_37 = (q * vec2(24.0, 38.0)) + vec2(T * 0.2199999988079071044921875, (-T) * 0.100000001490116119384765625);
    float _9767 = fbm(param_37);
    float foam = (gauss(param_35, param_36) * smoothstep(-0.14499999582767486572265625, -0.23999999463558197021484375, q.y)) * smoothstep(0.319999992847442626953125, 0.7200000286102294921875, _9767);
    col = mix(col, mix(_1920.c2.xyz, vec3(0.920000016689300537109375, 0.949999988079071044921875, 1.0), vec3(0.64999997615814208984375)), vec3(clamp(foam * 1.14999997615814208984375, 0.0, 0.89999997615814208984375)));
    vec2 h = q - vec2(-0.430000007152557373046875, -0.0350000001490116119384765625);
    vec2 param_38 = h * 90.0;
    float _9792 = fbm3(param_38);
    vec3 ws = vec3(0.60000002384185791015625, 0.62000000476837158203125, 0.699999988079071044921875) * (0.800000011920928955078125 + (0.300000011920928955078125 * _9792));
    vec2 param_39 = h - vec2(0.02999999932944774627685546875, 0.06800000369548797607421875);
    vec2 param_40 = vec2(0.00650000013411045074462890625, 0.0199999995529651641845703125);
    vec3 param_41 = col;
    vec3 param_42 = _1920.c0.xyz * 1.60000002384185791015625;
    float param_43 = box(param_39, param_40);
    lay(param_41, param_42, param_43);
    col = param_41;
    vec2 param_44 = h - vec2(0.0, 0.01600000075995922088623046875);
    vec2 param_45 = vec2(0.05200000107288360595703125, 0.026000000536441802978515625);
    vec3 param_46 = col;
    vec3 param_47 = ws * (0.62000000476837158203125 + (0.3499999940395355224609375 * smoothstep(-0.0500000007450580596923828125, 0.0500000007450580596923828125, h.x)));
    float param_48 = box(param_44, param_45);
    lay(param_46, param_47, param_48);
    col = param_46;
    float rf = max(((abs(h.x) * 0.0) + h.y) - 0.07500000298023223876953125, 0.039999999105930328369140625 - h.y);
    rf = max(rf, (abs(h.x) - 0.0599999986588954925537109375) + ((h.y - 0.039999999105930328369140625) * 0.4000000059604644775390625));
    vec2 param_49 = vec2(floor(h.x / 0.004999999888241291046142578125), floor(h.y / 0.006000000052154064178466796875));
    vec3 param_50 = col;
    vec3 param_51 = mix(vec3(0.1599999964237213134765625, 0.07999999821186065673828125, 0.100000001490116119384765625), vec3(0.4199999868869781494140625, 0.189999997615814208984375, 0.17000000178813934326171875), vec3(0.5 + (0.5 * smoothstep(0.100000001490116119384765625, 0.60000002384185791015625, fract(h.y / 0.006000000052154064178466796875))))) * (0.800000011920928955078125 + (0.4000000059604644775390625 * hash(param_49)));
    float param_52 = rf;
    lay(param_50, param_51, param_52);
    col = param_50;
    vec3 _9924;
    for (int i = 0; i < 3; i++)
    {
        vec2 w_1 = h - vec2((-0.0320000015199184417724609375) + (0.0320000015199184417724609375 * float(i)), (i == 1) ? 0.00999999977648258209228515625 : 0.017999999225139617919921875);
        bvec2 _9916 = bvec2(i == 1);
        vec2 param_53 = w_1;
        vec2 param_54 = vec2(_9916.x ? vec2(0.00650000013411045074462890625, 0.017999999225139617919921875).x : vec2(0.007199999876320362091064453125, 0.00779999978840351104736328125).x, _9916.y ? vec2(0.00650000013411045074462890625, 0.017999999225139617919921875).y : vec2(0.007199999876320362091064453125, 0.00779999978840351104736328125).y);
        float wd_1 = box(param_53, param_54);
        if (i == 1)
        {
            _9924 = vec3(0.23999999463558197021484375, 0.119999997317790985107421875, 0.0900000035762786865234375);
        }
        else
        {
            _9924 = mix(vec3(1.0, 0.86000001430511474609375, 0.519999980926513671875), vec3(1.0, 0.660000026226043701171875, 0.300000011920928955078125), vec3(smoothstep(0.0, 0.0089999996125698089599609375, length(w_1))));
        }
        vec3 param_55 = col;
        vec3 param_56 = _9924;
        float param_57 = wd_1;
        lay(param_55, param_56, param_57);
        col = param_55;
        if (i != 1)
        {
            vec3 param_58 = col;
            vec3 param_59 = vec3(0.300000011920928955078125, 0.23999999463558197021484375, 0.2199999988079071044921875);
            float param_60 = max(wd_1, min(abs(w_1.x), abs(w_1.y)) - 0.00069999997504055500030517578125);
            lay(param_58, param_59, param_60);
            col = param_58;
            col += (vec3(0.2199999988079071044921875, 0.14519999921321868896484375, 0.06599999964237213134765625) * exp((-max(wd_1, 0.0)) * 70.0));
        }
    }
    vec2 t = q - vec2(L.x, -0.070000000298023223876953125);
    float H = 0.2619999945163726806640625;
    float v = clamp(t.y / H, 0.0, 1.0);
    float tw = mix(0.036499999463558197021484375, 0.02150000073015689849853515625, pow(v, 0.800000011920928955078125));
    float sx = clamp(t.x / tw, -1.0, 1.0);
    float rn = sqrt(1.0 - (sx * sx));
    float shd = clamp((0.1599999964237213134765625 + (0.519999980926513671875 * rn)) + (0.5 * sx), 0.0, 1.0);
    float bnd = smoothstep(-0.006000000052154064178466796875, 0.006000000052154064178466796875, sin(((v * 15.69999980926513671875) + 0.300000011920928955078125) - (0.100000001490116119384765625 * rn)));
    vec3 pt = mix(vec3(0.62000000476837158203125, 0.12999999523162841796875, 0.119999997317790985107421875), vec3(0.87999999523162841796875, 0.87999999523162841796875, 0.89999997615814208984375), vec3(bnd));
    vec2 param_61 = vec2(asin(sx) * 9.0, t.y * 70.0);
    float _10050 = fbm3(param_61);
    pt *= (mix(mix(_1920.c1.xyz, vec3(0.300000011920928955078125), vec3(0.3499999940395355224609375)), vec3(0.980000019073486328125, 0.949999988079071044921875, 0.959999978542327880859375), vec3(shd)) * (0.839999973773956298828125 + (0.2599999904632568359375 * _10050)));
    pt *= (0.89999997615814208984375 + (0.100000001490116119384765625 * smoothstep(0.0, 0.25, fract(t.y / 0.007199999876320362091064453125))));
    vec3 param_62 = col;
    vec3 param_63 = pt;
    float param_64 = max(abs(t.x) - tw, max(-t.y, t.y - H));
    lay(param_62, param_63, param_64);
    col = param_62;
    for (int i_1 = 0; i_1 < 3; i_1++)
    {
        vec2 w_2 = t - vec2((0.0040000001899898052215576171875 * float(i_1)) - 0.0040000001899898052215576171875, 0.0500000007450580596923828125 + (0.07500000298023223876953125 * float(i_1)));
        vec2 param_65 = w_2;
        vec2 param_66 = vec2(0.0030000000260770320892333984375, 0.004999999888241291046142578125);
        vec3 param_67 = col;
        vec3 param_68 = mix(_1920.c0.xyz, vec3(1.0, 0.660000026226043701171875, 0.300000011920928955078125), vec3((i_1 == 1) ? 0.89999997615814208984375 : 0.25));
        float param_69 = min(box(param_65, param_66), length(w_2 - vec2(0.0, 0.004999999888241291046142578125)) - 0.0030000000260770320892333984375);
        lay(param_67, param_68, param_69);
        col = param_67;
    }
    vec2 param_70 = t - vec2(0.0, H + 0.00200000009499490261077880859375);
    vec2 param_71 = vec2(0.0309999994933605194091796875, 0.0035999999381601810455322265625);
    vec3 param_72 = col;
    vec3 param_73 = vec3(0.12999999523162841796875, 0.119999997317790985107421875, 0.17000000178813934326171875);
    float param_74 = box(param_70, param_71);
    lay(param_72, param_73, param_74);
    col = param_72;
    vec2 param_75 = t - vec2(0.0, H + 0.0130000002682209014892578125);
    vec2 param_76 = vec2(0.02999999932944774627685546875, 0.00850000046193599700927734375);
    float rail = max(box(param_75, param_76), min((abs(fract(t.x / 0.006000000052154064178466796875) - 0.5) * 0.006000000052154064178466796875) - 0.000600000028498470783233642578125, abs((t.y - H) - 0.0199999995529651641845703125) - 0.0007999999797903001308441162109375));
    vec2 lm = t - vec2(0.0, H + 0.0240000002086162567138671875);
    vec2 param_77 = lm;
    vec2 param_78 = vec2(0.0164999999105930328369140625, 0.01899999938905239105224609375);
    float gd = box(param_77, param_78);
    float flare = pow(max(fr * fr, 0.0), 6.0);
    vec3 param_79 = col;
    vec3 param_80 = mix(vec3(1.0, 0.800000011920928955078125, 0.4199999868869781494140625), vec3(1.0, 0.9700000286102294921875, 0.85000002384185791015625), vec3(exp((-dot(lm, lm)) * 9000.0))) * 1.0499999523162841796875;
    float param_81 = gd;
    lay(param_79, param_80, param_81);
    col = param_79;
    vec3 param_82 = col;
    vec3 param_83 = vec3(0.119999997317790985107421875, 0.10999999940395355224609375, 0.1599999964237213134765625);
    float param_84 = max(gd, (abs(fract(lm.x / 0.010999999940395355224609375) - 0.5) * 0.010999999940395355224609375) - 0.0007999999797903001308441162109375);
    lay(param_82, param_83, param_84);
    col = param_82;
    vec3 param_85 = col;
    vec3 param_86 = vec3(0.1599999964237213134765625, 0.14000000059604644775390625, 0.20000000298023223876953125);
    float param_87 = rail;
    lay(param_85, param_86, param_87);
    col = param_85;
    vec2 dm = t - vec2(0.0, H + 0.0430000014603137969970703125);
    vec2 param_88 = dm;
    vec2 param_89 = vec2(0.02150000073015689849853515625, 0.0199999995529651641845703125);
    float dome = max(ell(param_88, param_89), -dm.y);
    vec2 param_90 = dm - vec2(0.0, 0.026000000536441802978515625);
    vec2 param_91 = vec2(0.0007999999797903001308441162109375, 0.0089999996125698089599609375);
    vec3 param_92 = col;
    vec3 param_93 = mix(vec3(0.23999999463558197021484375, 0.0599999986588954925537109375, 0.07999999821186065673828125), vec3(0.7200000286102294921875, 0.2199999988079071044921875, 0.180000007152557373046875), vec3(clamp(0.5 + (dm.x * 26.0), 0.0, 1.0)));
    float param_94 = min(dome, box(param_90, param_91));
    lay(param_92, param_93, param_94);
    col = param_92;
    float ld = length(q - L);
    col += (vec3(1.0, 0.819999992847442626953125, 0.4799999892711639404296875) * (((0.449999988079071044921875 * exp((-ld) * 26.0)) + (0.17000000178813934326171875 * exp((-ld) * 7.0))) + ((flare * 0.3499999940395355224609375) * exp((-ld) * 9.0))));
    return col;
}

void houses(inout vec3 col, vec2 q, float base, float cell, float seed, float z, vec3 haze, float hk, vec2 mp, float T)
{
    float ci = floor(q.x / cell);
    vec3 _10491;
    vec3 _10499;
    float _10596;
    float _10838;
    float _10951;
    for (int k = -1; k <= 1; k++)
    {
        float id = ci + float(k);
        vec2 param = vec2(id, seed);
        vec2 h = hash2(param);
        vec2 param_1 = vec2(id, seed + 5.0);
        vec2 h2 = hash2(param_1);
        float w = cell * (0.5 + (0.100000001490116119384765625 * h.x));
        float H = cell * (0.949999988079071044921875 + (1.0 * h.y));
        vec2 p = q - vec2(((id + 0.5) + ((h2.x - 0.5) * 0.23999999463558197021484375)) * cell, base);
        float rh = cell * (0.62000000476837158203125 + (0.449999988079071044921875 * h2.y));
        bool _10386 = p.y > (H + (rh * 1.5));
        bool _10399;
        if (!_10386)
        {
            _10399 = abs(p.x) > ((w * 1.12000000476837158203125) + (cell * 0.0599999986588954925537109375));
        }
        else
        {
            _10399 = _10386;
        }
        if (_10399)
        {
            continue;
        }
        bool gable = h2.x > 0.4199999868869781494140625;
        vec2 ch = p - vec2(w * ((h.x > 0.5) ? 0.519999980926513671875 : (-0.519999980926513671875)), H + (rh * 0.62000000476837158203125));
        vec2 param_2 = floor((ch / vec2(cell)) * vec2(28.0, 40.0));
        vec3 brick = mix(_1920.c1.xyz * 0.550000011920928955078125, vec3(0.3400000035762786865234375, 0.20000000298023223876953125, 0.20000000298023223876953125), vec3(0.550000011920928955078125)) * (0.75 + (0.4000000059604644775390625 * hash(param_2)));
        vec2 param_3 = ch;
        vec2 param_4 = vec2(cell * 0.054999999701976776123046875, cell * 0.23999999463558197021484375);
        vec3 param_5 = col;
        vec3 param_6 = mix(brick, haze, vec3(hk));
        float param_7 = box(param_3, param_4);
        lay(param_5, param_6, param_7);
        col = param_5;
        vec2 param_8 = ch - vec2(0.0, cell * 0.23999999463558197021484375);
        vec2 param_9 = vec2(cell * 0.07500000298023223876953125, cell * 0.02199999988079071044921875);
        vec3 param_10 = col;
        vec3 param_11 = mix(brick * 1.2999999523162841796875, haze, vec3(hk));
        float param_12 = box(param_8, param_9);
        lay(param_10, param_11, param_12);
        col = param_10;
        if (h.y < 0.25)
        {
            _10491 = vec3(0.560000002384185791015625, 0.37999999523162841796875, 0.300000011920928955078125);
        }
        else
        {
            if (h.y < 0.5)
            {
                _10499 = vec3(0.5, 0.4600000083446502685546875, 0.4000000059604644775390625);
            }
            else
            {
                bvec3 _10509 = bvec3(h.y < 0.75);
                _10499 = vec3(_10509.x ? vec3(0.36000001430511474609375, 0.4199999868869781494140625, 0.5).x : vec3(0.519999980926513671875, 0.319999992847442626953125, 0.36000001430511474609375).x, _10509.y ? vec3(0.36000001430511474609375, 0.4199999868869781494140625, 0.5).y : vec3(0.519999980926513671875, 0.319999992847442626953125, 0.36000001430511474609375).y, _10509.z ? vec3(0.36000001430511474609375, 0.4199999868869781494140625, 0.5).z : vec3(0.519999980926513671875, 0.319999992847442626953125, 0.36000001430511474609375).z);
            }
            _10491 = _10499;
        }
        vec3 pl = _10491;
        vec2 param_13 = ((p / vec2(cell)) * 5.0) + vec2(id);
        float _10529 = fbm3(param_13);
        pl *= (mix(_1920.c1.xyz * 1.5, vec3(0.75), vec3(0.2800000011920928955078125)) * (0.699999988079071044921875 + (0.5 * _10529)));
        pl *= (0.699999988079071044921875 + (0.300000011920928955078125 * smoothstep(-w, w, p.x * sign(mp.x - q.x))));
        vec2 param_14 = p - vec2(0.0, (H * 0.5) - cell);
        vec2 param_15 = vec2(w, (H * 0.5) + cell);
        float wall = box(param_14, param_15);
        float t = (p.y - H) / rh;
        float gb = max(abs(p.x) - (w * (1.0 - t)), H - p.y);
        if (gable)
        {
            _10596 = min(wall, gb * 0.699999988079071044921875);
        }
        else
        {
            _10596 = wall;
        }
        vec3 param_16 = col;
        vec3 param_17 = mix(pl, haze, vec3(hk));
        float param_18 = _10596;
        lay(param_16, param_17, param_18);
        col = param_16;
        float nx = (h.x > 0.5) ? 3.0 : 2.0;
        vec2 wc = vec2((2.0 * w) / nx, cell * 0.439999997615814208984375);
        vec2 wi = floor(vec2(p.x + w, (p.y - H) + (cell * 4.400000095367431640625)) / wc);
        vec2 wf = (fract(vec2(p.x + w, (p.y - H) + (cell * 4.400000095367431640625)) / wc) - vec2(0.5)) * wc;
        vec2 param_19 = wi + vec2(id * 7.0, seed);
        vec2 param_20 = (wi + vec2(floor((T / 31.0) + (h.x * 5.0)))) + vec2(id);
        float on = step(hash(param_19), 0.5) * step(0.0599999986588954925537109375, hash(param_20));
        vec2 ws = vec2(cell * 0.0949999988079071044921875, cell * 0.12999999523162841796875);
        vec2 param_21 = wf;
        vec2 param_22 = ws;
        float wd = box(param_21, param_22);
        bool _10707 = p.y < (H - (cell * 0.0599999986588954925537109375));
        bool _10715;
        if (_10707)
        {
            _10715 = abs(p.x) < w;
        }
        else
        {
            _10715 = _10707;
        }
        if (_10715)
        {
            vec3 param_23 = col;
            vec3 param_24 = mix(pl * 1.35000002384185791015625, haze, vec3(hk));
            float param_25 = wd - (cell * 0.026000000536441802978515625);
            lay(param_23, param_24, param_25);
            col = param_23;
            vec2 param_26 = wi + vec2(3.0);
            vec3 gls = mix(mix(_1920.c0.xyz, _1920.c1.xyz, vec3(0.800000011920928955078125)), mix(vec3(1.0, 0.60000002384185791015625, 0.23999999463558197021484375), vec3(1.0, 0.85000002384185791015625, 0.519999980926513671875), vec3(smoothstep(-ws.y, ws.y, wf.y) * hash(param_26))), vec3(on));
            gls *= (1.0 - ((0.3499999940395355224609375 * on) * smoothstep(ws.x * 0.3499999940395355224609375, ws.x, abs(wf.x))));
            vec3 param_27 = col;
            vec3 param_28 = mix(gls, haze, vec3(hk * 0.64999997615814208984375));
            float param_29 = wd;
            lay(param_27, param_28, param_29);
            col = param_27;
            vec3 param_30 = col;
            vec3 param_31 = mix(pl * 1.2000000476837158203125, haze, vec3(hk));
            float param_32 = max(wd, min(abs(wf.x), abs(wf.y - (ws.y * 0.25))) - (cell * 0.00999999977648258209228515625));
            lay(param_30, param_31, param_32);
            col = param_30;
            col += ((((vec3(1.0, 0.660000026226043701171875, 0.300000011920928955078125) * on) * 0.17000000178813934326171875) * exp(((-max(wd, 0.0)) / cell) * 13.0)) * (1.0 - hk));
        }
        if (gable)
        {
            _10838 = max(abs(abs(p.x) - (w * (1.0 - t))) - (cell * 0.054999999701976776123046875), (H - (cell * 0.0900000035762786865234375)) - p.y);
        }
        else
        {
            _10838 = max((abs(p.x) - (w * 1.10000002384185791015625)) + ((p.y - H) * 0.300000011920928955078125), max(H - p.y, (p.y - H) - (rh * 0.800000011920928955078125)));
        }
        float rf = _10838;
        if (gable)
        {
            rf = max(rf * 0.699999988079071044921875, ((p.y - H) - rh) - (cell * 0.0599999986588954925537109375));
        }
        float ty = p.y / (cell * 0.05200000107288360595703125);
        vec2 param_33 = vec2(floor(((p.x / cell) * 22.0) + (0.5 * mod(floor(ty), 2.0))), floor(ty));
        vec3 tile = mix(vec3(0.23999999463558197021484375, 0.10999999940395355224609375, 0.119999997317790985107421875), vec3(0.5, 0.23000000417232513427734375, 0.189999997615814208984375), vec3(hash(param_33))) * mix(_1920.c1.xyz * 1.60000002384185791015625, vec3(0.800000011920928955078125), vec3(0.300000011920928955078125));
        tile *= (0.60000002384185791015625 + (0.449999988079071044921875 * smoothstep(0.0, 0.5, fract(ty))));
        if (gable)
        {
            _10951 = sign(p.x) * sign(mp.x - q.x);
        }
        else
        {
            _10951 = (p.y - H) / rh;
        }
        tile += ((mix(_1920.c2.xyz, vec3(0.89999997615814208984375, 0.920000016689300537109375, 1.0), vec3(0.4000000059604644775390625)) * 0.1500000059604644775390625) * smoothstep(0.449999988079071044921875, 0.949999988079071044921875, _10951));
        vec3 param_34 = col;
        vec3 param_35 = mix(tile, haze, vec3(hk));
        float param_36 = rf;
        lay(param_34, param_35, param_36);
        col = param_34;
        if (gable)
        {
            vec2 av = p - vec2(0.0, H + (rh * 0.300000011920928955078125));
            float ad = length(av) - (cell * 0.07999999821186065673828125);
            vec3 param_37 = col;
            vec3 param_38 = mix(pl * 1.2999999523162841796875, haze, vec3(hk));
            float param_39 = ad - (cell * 0.02199999988079071044921875);
            lay(param_37, param_38, param_39);
            col = param_37;
            vec3 param_40 = col;
            vec3 param_41 = mix(mix(_1920.c0.xyz, vec3(1.0, 0.7400000095367431640625, 0.36000001430511474609375), vec3(step(0.3499999940395355224609375, h.x))), haze, vec3(hk * 0.64999997615814208984375));
            float param_42 = max(ad, (cell * 0.0089999996125698089599609375) - min(abs(av.x), abs(av.y)));
            lay(param_40, param_41, param_42);
            col = param_40;
        }
    }
}

vec3 sCat(vec2 q, float T)
{
    vec2 mp = vec2(0.25, 0.07500000298023223876953125);
    vec3 col = mix(mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.25)), _1920.c1.xyz, vec3(smoothstep(-0.20000000298023223876953125, 0.2199999988079071044921875, q.y)));
    col = mix(col, _1920.c0.xyz, vec3(smoothstep(0.119999997317790985107421875, 0.550000011920928955078125, q.y)));
    vec2 param = q;
    float param_1 = T;
    col += ((starField(param, param_1) * smoothstep(-0.0500000007450580596923828125, 0.25, q.y)) * 0.800000011920928955078125);
    vec3 param_2 = col;
    vec2 param_3 = q - mp;
    float param_4 = 0.185000002384185791015625;
    vec3 param_5 = vec3(1.0, 0.89999997615814208984375, 0.7200000286102294921875);
    vec3 _11104 = moonAt(param_2, param_3, param_4, param_5);
    col = _11104;
    vec2 u = vec2((q.x * 1.60000002384185791015625) + (T * 0.006000000052154064178466796875), (q.y * 6.0) + 2.0);
    vec2 param_6 = u;
    float _11120 = fbm(param_6);
    float cn = _11120;
    vec2 param_7 = u + (normalize((mp - q) + vec2(0.001000000047497451305389404296875)) * 0.100000001490116119384765625);
    float _11132 = fbm(param_7);
    float cu = _11132;
    col = mix(col, mix(mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.4000000059604644775390625)), mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.800000011920928955078125)), vec3(clamp(0.4199999868869781494140625 + ((cn - cu) * 4.0), 0.0, 1.0))), vec3(smoothstep(0.5, 0.699999988079071044921875, cn) * 0.660000026226043701171875));
    vec3 haze = mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.62000000476837158203125));
    vec2 k = q - vec2(-0.439999997615814208984375, -0.119999997317790985107421875);
    for (int i = 0; i < 2; i++)
    {
        vec2 t = k - vec2((i == 0) ? (-0.034000001847743988037109375) : 0.034000001847743988037109375, 0.0);
        vec2 param_8 = t - vec2(0.0, 0.07999999821186065673828125);
        vec2 param_9 = vec2(0.0199999995529651641845703125, 0.115000002086162567138671875);
        float b = box(param_8, param_9);
        float sp = max(abs(t.x) - (0.0234999991953372955322265625 * pow(clamp(1.0 - ((t.y - 0.194999992847442626953125) / 0.1500000059604644775390625), 0.0, 1.0), 1.14999997615814208984375)), 0.194999992847442626953125 - t.y);
        vec2 param_10 = t * 80.0;
        float _11231 = fbm3(param_10);
        vec3 st = (mix(_1920.c1.xyz * 0.800000011920928955078125, haze, vec3(0.449999988079071044921875)) * (0.819999992847442626953125 + (0.300000011920928955078125 * _11231))) * (0.85000002384185791015625 + (0.3499999940395355224609375 * smoothstep(-0.0199999995529651641845703125, 0.0199999995529651641845703125, t.x)));
        vec3 param_11 = col;
        vec3 param_12 = st;
        float param_13 = b;
        lay(param_11, param_12, param_13);
        col = param_11;
        vec3 param_14 = col;
        vec3 param_15 = st * 0.819999992847442626953125;
        float param_16 = sp;
        lay(param_14, param_15, param_16);
        col = param_14;
        vec2 param_17 = t - vec2(0.0, 0.14000000059604644775390625);
        vec2 param_18 = vec2(0.0041999998502433300018310546875, 0.01600000075995922088623046875);
        vec3 param_19 = col;
        vec3 param_20 = mix(_1920.c0.xyz, vec3(1.0, 0.660000026226043701171875, 0.300000011920928955078125), vec3((i == 1) ? 0.800000011920928955078125 : 0.3499999940395355224609375));
        float param_21 = min(box(param_17, param_18), length(t - vec2(0.0, 0.15600000321865081787109375)) - 0.0041999998502433300018310546875);
        lay(param_19, param_20, param_21);
        col = param_19;
    }
    float rx = q.x - 0.23499999940395355224609375;
    float ridge = ((-0.20499999821186065673828125) - (0.300000011920928955078125 * max(rx - 0.4199999868869781494140625, 0.0))) - (0.4199999868869781494140625 * max((-rx) - 0.14000000059604644775390625, 0.0));
    if (q.y > (ridge - 0.01400000043213367462158203125))
    {
        vec3 param_22 = col;
        vec2 param_23 = q;
        float param_24 = -0.2150000035762786865234375;
        float param_25 = 0.06599999964237213134765625;
        float param_26 = 91.0;
        float param_27 = 0.0;
        vec3 param_28 = haze;
        float param_29 = 0.5;
        vec2 param_30 = mp;
        float param_31 = T;
        houses(param_22, param_23, param_24, param_25, param_26, param_27, param_28, param_29, param_30, param_31);
        col = param_22;
        col = mix(col, haze, vec3(0.3499999940395355224609375 * smoothstep(-0.039999999105930328369140625, -0.23999999463558197021484375, q.y)));
        vec3 param_32 = col;
        vec2 param_33 = q + vec2(0.02999999932944774627685546875, 0.0);
        float param_34 = -0.3449999988079071044921875;
        float param_35 = 0.1040000021457672119140625;
        float param_36 = 92.0;
        float param_37 = 0.5;
        vec3 param_38 = haze;
        float param_39 = 0.23999999463558197021484375;
        vec2 param_40 = mp;
        float param_41 = T;
        houses(param_32, param_33, param_34, param_35, param_36, param_37, param_38, param_39, param_40, param_41);
        col = param_32;
        col = mix(col, haze * 0.800000011920928955078125, vec3(0.300000011920928955078125 * smoothstep(-0.1599999964237213134765625, -0.37999999523162841796875, q.y)));
        vec3 param_42 = col;
        vec2 param_43 = q + vec2(-0.0199999995529651641845703125, 0.0);
        float param_44 = -0.545000016689300537109375;
        float param_45 = 0.1550000011920928955078125;
        float param_46 = 93.0;
        float param_47 = 1.0;
        vec3 param_48 = haze;
        float param_49 = 0.0599999986588954925537109375;
        vec2 param_50 = mp;
        float param_51 = T;
        houses(param_42, param_43, param_44, param_45, param_46, param_47, param_48, param_49, param_50, param_51);
        col = param_42;
        float _11403;
        for (int i_1 = 0; i_1 < 3; i_1++)
        {
            if (i_1 == 0)
            {
                _11403 = -0.62000000476837158203125;
            }
            else
            {
                _11403 = (i_1 == 1) ? 0.04500000178813934326171875 : 0.660000026226043701171875;
            }
            vec2 s = q - vec2(_11403, (i_1 == 1) ? (-0.064999997615814208984375) : (-0.100000001490116119384765625));
            bool _11419 = s.y < 0.0;
            bool _11426;
            if (!_11419)
            {
                _11426 = s.y > 0.300000011920928955078125;
            }
            else
            {
                _11426 = _11419;
            }
            if (_11426)
            {
                continue;
            }
            float w = 0.006000000052154064178466796875 + (s.y * 0.10999999940395355224609375);
            float cx = (0.100000001490116119384765625 * s.y) + (0.01200000010430812835693359375 * sin(((s.y * 24.0) - (T * 0.5)) + float(i_1)));
            float param_52 = s.x - cx;
            float param_53 = w;
            vec2 param_54 = vec2(s.x * 16.0, (s.y * 11.0) - (T * 0.20000000298023223876953125));
            float _11477 = fbm3(param_54);
            col = mix(col, mix(haze, _1920.c3.xyz, vec3(0.25)), vec3((((gauss(param_52, param_53) * (0.20000000298023223876953125 + (0.89999997615814208984375 * _11477))) * 0.4199999868869781494140625) * smoothstep(0.300000011920928955078125, 0.02999999932944774627685546875, s.y)) * smoothstep(0.0, 0.0199999995529651641845703125, s.y)));
        }
    }
    float dep = ridge - q.y;
    if (dep > (-0.0199999995529651641845703125))
    {
        float v = (dep * (1.0 + (dep * 0.60000002384185791015625))) / 0.02999999932944774627685546875;
        float r = floor(v);
        float fx = (rx / (0.034000001847743988037109375 + (dep * 0.02199999988079071044921875))) + (0.5 * mod(r, 2.0));
        vec2 c = vec2(fract(fx) - 0.5, fract(v));
        float round_ = (c.y - 0.800000011920928955078125) + ((1.0499999523162841796875 * c.x) * c.x);
        float cv = sqrt(max(1.0 - ((3.599999904632568359375 * c.x) * c.x), 0.0));
        vec2 param_55 = vec2(floor(fx), r);
        float hh = hash(param_55);
        vec3 tl = mix(vec3(0.20999999344348907470703125, 0.0900000035762786865234375, 0.119999997317790985107421875), vec3(0.4600000083446502685546875, 0.20000000298023223876953125, 0.189999997615814208984375), vec3(hh)) * mix(_1920.c1.xyz * 1.5, vec3(0.800000011920928955078125), vec3(0.319999992847442626953125));
        tl *= (((0.4199999868869781494140625 + (0.62000000476837158203125 * cv)) * (0.519999980926513671875 + (0.550000011920928955078125 * c.y))) * (1.0 - (0.550000011920928955078125 * smoothstep(-0.039999999105930328369140625, 0.100000001490116119384765625, round_))));
        tl += (((((mix(_1920.c3.xyz, vec3(1.0), vec3(0.300000011920928955078125)) * 0.1500000059604644775390625) * smoothstep(0.100000001490116119384765625, 0.3400000035762786865234375, c.x)) * smoothstep(0.5, 0.36000001430511474609375, c.x)) * (0.4000000059604644775390625 + (0.60000002384185791015625 * exp((-dep) * 5.0)))) * (0.699999988079071044921875 + (0.60000002384185791015625 * hh)));
        tl *= (1.0 - (0.449999988079071044921875 * smoothstep(0.0500000007450580596923828125, 0.3499999940395355224609375, dep)));
        vec3 param_56 = col;
        vec3 param_57 = tl;
        float param_58 = -dep;
        lay(param_56, param_57, param_58);
        col = param_56;
        float rr = fract(rx / 0.048000000417232513427734375) - 0.5;
        float rd = (abs(dep - 0.0035000001080334186553955078125) - 0.0087999999523162841796875) - (0.00179999996908009052276611328125 * smoothstep(0.300000011920928955078125, 0.4799999892711639404296875, rr));
        vec3 param_59 = col;
        vec3 param_60 = mix(vec3(0.20000000298023223876953125, 0.0900000035762786865234375, 0.119999997317790985107421875), mix(_1920.c3.xyz, vec3(0.60000002384185791015625, 0.300000011920928955078125, 0.2599999904632568359375), vec3(0.550000011920928955078125)) * 0.7400000095367431640625, vec3(smoothstep(0.01200000010430812835693359375, -0.006000000052154064178466796875, dep))) * (0.75 + (0.3499999940395355224609375 * smoothstep(-0.5, 0.449999988079071044921875, rr)));
        float param_61 = rd;
        lay(param_59, param_60, param_61);
        col = param_59;
    }
    float cs = 0.23499999940395355224609375;
    vec2 p = (q - vec2(0.2249999940395355224609375, -0.19799999892711639404296875)) / vec2(cs);
    float px = AA / cs;
    float br = 1.0 + (0.00999999977648258209228515625 * sin(T * 1.10000002384185791015625));
    vec2 param_62 = vec2(p.x * 80.0, p.y * 70.0);
    float fur = 0.007000000216066837310791015625 * (_noise(param_62) - 0.5);
    vec2 param_63 = p - vec2(0.0, 0.20000000298023223876953125);
    vec2 param_64 = vec2(0.2150000035762786865234375 * br, 0.2150000035762786865234375);
    vec2 param_65 = p - vec2(0.0, 0.4199999868869781494140625);
    vec2 param_66 = vec2(0.13500000536441802978515625 * br, 0.2249999940395355224609375);
    float param_67 = ell(param_63, param_64);
    float param_68 = ell(param_65, param_66);
    float param_69 = 0.100000001490116119384765625;
    float cat = smin(param_67, param_68, param_69);
    float hx = 0.01200000010430812835693359375 * sin(T * 0.20999999344348907470703125);
    vec2 hp = p - vec2(hx, 0.689999997615814208984375);
    vec2 param_70 = hp;
    vec2 param_71 = vec2(0.12999999523162841796875, 0.108000002801418304443359375);
    float hd = ell(param_70, param_71);
    float tw = 0.02199999988079071044921875 * smoothstep(0.98500001430511474609375, 1.0, sin(T * 0.89999997615814208984375));
    vec2 param_72 = hp;
    vec2 param_73 = vec2(-0.078000001609325408935546875, 0.0599999986588954925537109375);
    vec2 param_74 = vec2((-0.1019999980926513671875) - tw, 0.180000007152557373046875);
    float param_75 = 0.0500000007450580596923828125;
    float param_76 = 0.0040000001899898052215576171875;
    float param_77 = hd;
    float param_78 = tcap(param_72, param_73, param_74, param_75, param_76);
    float param_79 = 0.017999999225139617919921875;
    hd = smin(param_77, param_78, param_79);
    vec2 param_80 = hp;
    vec2 param_81 = vec2(0.078000001609325408935546875, 0.0599999986588954925537109375);
    vec2 param_82 = vec2(0.1019999980926513671875, 0.180000007152557373046875);
    float param_83 = 0.0500000007450580596923828125;
    float param_84 = 0.0040000001899898052215576171875;
    float param_85 = hd;
    float param_86 = tcap(param_80, param_81, param_82, param_83, param_84);
    float param_87 = 0.017999999225139617919921875;
    hd = smin(param_85, param_86, param_87);
    float param_88 = cat;
    float param_89 = hd;
    float param_90 = 0.054999999701976776123046875;
    cat = smin(param_88, param_89, param_90) + fur;
    float tl_1 = 1.0;
    vec2 pa = vec2(0.1500000059604644775390625, 0.0500000007450580596923828125);
    for (int i_2 = 1; i_2 <= 7; i_2++)
    {
        float t_1 = float(i_2) / 7.0;
        vec2 pb = vec2((0.1500000059604644775390625 + (0.300000011920928955078125 * t_1)) + (((0.0500000007450580596923828125 * sin((T * 0.60000002384185791015625) + (t_1 * 2.0))) * t_1) * t_1), (0.0500000007450580596923828125 - (0.20000000298023223876953125 * sin(t_1 * 2.5))) + (((0.12999999523162841796875 * t_1) * t_1) * (1.0 + (0.60000002384185791015625 * sin(T * 0.60000002384185791015625)))));
        vec2 param_91 = p;
        vec2 param_92 = pa;
        vec2 param_93 = pb;
        float param_94 = 0.03599999845027923583984375 - (0.00200000009499490261077880859375 * float(i_2 - 1));
        float param_95 = 0.03599999845027923583984375 - (0.00200000009499490261077880859375 * float(i_2));
        float param_96 = tl_1;
        float param_97 = tcap(param_91, param_92, param_93, param_94, param_95);
        float param_98 = 0.01200000010430812835693359375;
        tl_1 = smin(param_96, param_97, param_98);
        pa = pb;
    }
    float _all = min(cat, tl_1 + fur);
    vec2 param_99 = p * vec2(70.0, 24.0);
    vec3 cc = mix(_1920.c0.xyz * 0.449999988079071044921875, _1920.c1.xyz * 0.550000011920928955078125, vec3((0.5 * _noise(param_99)) * smoothstep(0.0, -0.119999997317790985107421875, _all)));
    float rim = exp(_all * 60.0) * clamp(0.100000001490116119384765625 + (0.89999997615814208984375 * p.y), 0.0, 1.0);
    cc += ((mix(_1920.c3.xyz, vec3(1.0, 0.89999997615814208984375, 0.75), vec3(0.4000000059604644775390625)) * rim) * 0.62000000476837158203125);
    return mix(col, cc, vec3(smoothstep(px, -px, _all)));
}

void koi(inout vec3 col, vec2 q, float T, float s, float L, vec2 c, vec2 R, float sp)
{
    float a = (T * sp) + (s * 2.400000095367431640625);
    vec2 pos = c + vec2(cos(a) * R.x, (sin(a * 1.0) * R.y) + (0.02999999932944774627685546875 * sin(a * 2.0)));
    vec2 vel = normalize(vec2((-sin(a)) * R.x, (cos(a) * R.y) + (0.0599999986588954925537109375 * cos(a * 2.0))) * sign(sp));
    vec2 r = q - pos;
    vec2 p = vec2(-dot(r, vel), dot(r, vec2(-vel.y, vel.x))) / vec2(L);
    bool _12031 = p.x < (-0.64999997615814208984375);
    bool _12038;
    if (!_12031)
    {
        _12038 = p.x > 1.0499999523162841796875;
    }
    else
    {
        _12038 = _12031;
    }
    bool _12046;
    if (!_12038)
    {
        _12046 = abs(p.y) > 0.5;
    }
    else
    {
        _12046 = _12038;
    }
    if (_12046)
    {
        return;
    }
    float px = AA / L;
    float u = p.x + 0.449999988079071044921875;
    float wave = ((0.054999999701976776123046875 * sin(((u * 4.400000095367431640625) - (T * 2.099999904632568359375)) + (s * 5.0))) * smoothstep(0.100000001490116119384765625, 1.0, u)) * (0.4000000059604644775390625 + u);
    float v = p.y - wave;
    float w = (((0.1180000007152557373046875 * pow(clamp(u, 0.0, 1.0), 0.4799999892711639404296875)) * pow(clamp(1.03999996185302734375 - u, 0.0, 1.0), 0.7200000286102294921875)) * 1.62000000476837158203125) + 0.0040000001899898052215576171875;
    float d = max(abs(v) - w, max(-u, u - 1.0));
    vec3 wht = vec3(0.980000019073486328125, 0.939999997615814208984375, 0.87999999523162841796875);
    vec3 red = vec3(0.930000007152557373046875, 0.2800000011920928955078125, 0.07999999821186065673828125);
    float kind = fract(s * 0.37000000476837158203125);
    if (kind > 0.660000026226043701171875)
    {
        wht = vec3(1.0, 0.699999988079071044921875, 0.2199999988079071044921875);
        red = vec3(0.959999978542327880859375, 0.4799999892711639404296875, 0.100000001490116119384765625);
    }
    for (int k = 0; k < 2; k++)
    {
        float sg = (k == 0) ? 1.0 : (-1.0);
        vec2 f = vec2(u - 0.2700000107288360595703125, (v * sg) - (w * 0.75));
        vec2 param = f;
        float param_1 = (-0.699999988079071044921875) - (0.14000000059604644775390625 * sin(((T * 1.39999997615814208984375) + s) + float(k)));
        f = rot(param, param_1);
        vec2 param_2 = f - vec2(0.085000000894069671630859375, 0.0);
        vec2 param_3 = vec2(0.104999996721744537353515625, 0.0460000000894069671630859375);
        float fd = max(ell(param_2, param_3), -f.x);
        float st = 0.550000011920928955078125 + (0.449999988079071044921875 * sin(atan(f.y, f.x + 0.0199999995529651641845703125) * 26.0));
        col = mix(col, mix(wht, red, vec3(0.1500000059604644775390625)) * (0.550000011920928955078125 + (0.3499999940395355224609375 * st)), vec3(smoothstep(px, -px, fd) * 0.579999983310699462890625));
    }
    vec2 t = vec2(u - 0.9700000286102294921875, p.y - ((0.054999999701976776123046875 * sin(((clamp(u, 0.0, 1.35000002384185791015625) * 4.400000095367431640625) - (T * 2.099999904632568359375)) + (s * 5.0))) * (0.4000000059604644775390625 + u)));
    float tw = 0.017999999225139617919921875 + ((0.319999992847442626953125 * t.x) * (1.0 - (0.89999997615814208984375 * t.x)));
    float td = max(abs(t.y) - tw, max(-t.x, (t.x - 0.300000011920928955078125) + (0.1599999964237213134765625 * exp(((-t.y) * t.y) * 260.0))));
    float ts = 0.550000011920928955078125 + (0.449999988079071044921875 * sin((t.y / max(tw, 0.00999999977648258209228515625)) * 15.0));
    col = mix(col, mix(wht, red, vec3(0.25)) * (0.5 + (0.4000000059604644775390625 * ts)), vec3(smoothstep(px * 1.5, (-px) * 1.5, td) * (0.7799999713897705078125 - (1.2999999523162841796875 * max(t.x, 0.0)))));
    float nv = clamp(v / max(w, 0.001000000047497451305389404296875), -1.0, 1.0);
    float nz = sqrt(1.0 - (nv * nv));
    vec2 param_4 = vec2((u * 5.0) + (s * 9.0), (nv * 1.2999999523162841796875) + s);
    float _12314 = fbm(param_4);
    float pt = _12314;
    vec3 b = mix(wht, red, vec3(smoothstep(0.4699999988079071044921875, 0.5099999904632568359375, pt)));
    if ((kind > 0.3300000131130218505859375) && (kind <= 0.660000026226043701171875))
    {
        vec2 param_5 = vec2((u * 7.0) + (s * 3.0), (nv * 1.7999999523162841796875) + 7.0);
        float _12343 = fbm(param_5);
        b = mix(b, vec3(0.0500000007450580596923828125, 0.0500000007450580596923828125, 0.070000000298023223876953125), vec3(smoothstep(0.60000002384185791015625, 0.62999999523162841796875, _12343)));
    }
    vec2 sc = vec2(u * 46.0, asin(nv) * 5.19999980926513671875);
    sc.x += (0.5 * mod(floor(sc.y), 2.0));
    vec2 sf = fract(sc) - vec2(0.5);
    float scl = smoothstep(0.550000011920928955078125, 0.25, length(sf + vec2(0.1500000059604644775390625, 0.0)));
    b *= mix(1.0, 0.800000011920928955078125 + (0.2599999904632568359375 * scl), smoothstep(0.20000000298023223876953125, 0.300000011920928955078125, u) * smoothstep(1.0, 0.85000002384185791015625, u));
    float key = clamp(dot(normalize(vec3(vec2(-vel.y, vel.x) * nv, nz)), vec3(-0.3522082269191741943359375, 0.553470075130462646484375, 0.7547318935394287109375)), 0.0, 1.0);
    b *= (0.300000011920928955078125 + (0.800000011920928955078125 * key));
    b += (vec3(0.28799998760223388671875, 0.319999992847442626953125, 0.319999992847442626953125) * pow(key, 14.0));
    b = mix(b, _1920.c1.xyz, vec3(0.119999997317790985107421875));
    b = mix(b, mix(wht, red, vec3(0.300000011920928955078125)) * 0.62000000476837158203125, vec3(((smoothstep(0.01200000010430812835693359375, 0.0040000001899898052215576171875, abs(v - (0.00999999977648258209228515625 * sin((u * 9.0) - T)))) * smoothstep(0.319999992847442626953125, 0.4199999868869781494140625, u)) * smoothstep(0.7400000095367431640625, 0.62000000476837158203125, u)) * 0.75));
    b = mix(b, vec3(0.02999999932944774627685546875), vec3(smoothstep(px, -px, length(vec2(u - 0.104999996721744537353515625, abs(v) - 0.05200000107288360595703125)) - 0.010999999940395355224609375)));
    col = mix(col, b, vec3(smoothstep(px, -px, d)));
}

float padD(inout vec2 p, float r, float a)
{
    vec2 param = p;
    float param_1 = a;
    p = rot(param, param_1);
    float an = atan(p.y, p.x);
    float d = length(p) - (r * ((1.0 + (0.017999999225139617919921875 * sin(an * 9.0))) + (0.00999999977648258209228515625 * sin((an * 17.0) + 1.0))));
    return max(d, ((-(abs(an) - 0.20000000298023223876953125)) * length(p)) * 0.89999997615814208984375);
}

vec3 sKoi(vec2 q, float T)
{
    vec2 rq = q + (vec2(sin((q.y * 21.0) + (T * 0.699999988079071044921875)), cos((q.x * 19.0) + (T * 0.60000002384185791015625))) * 0.006000000052154064178466796875);
    vec2 param = (rq * 2.099999904632568359375) + vec2(3.0);
    float _12506 = fbm(param);
    vec3 col = mix(_1920.c0.xyz, _1920.c1.xyz, vec3(0.3499999940395355224609375 + (0.64999997615814208984375 * _12506)));
    vec2 gq = rq * 24.0;
    vec2 gi = floor(gq);
    float m1 = 9.0;
    vec2 mid = vec2(0.0);
    for (int y = -1; y <= 1; y++)
    {
        for (int x = -1; x <= 1; x++)
        {
            vec2 c = gi + vec2(float(x), float(y));
            vec2 param_1 = c;
            vec2 param_2 = c + vec2(3.0);
            float d = length(((gq - c) - vec2(0.5)) - ((hash2(param_1) - vec2(0.5)) * 0.699999988079071044921875)) / (0.62000000476837158203125 + (0.550000011920928955078125 * hash(param_2)));
            if (d < m1)
            {
                m1 = d;
                mid = c;
            }
        }
    }
    float peb = smoothstep(0.949999988079071044921875, 0.3499999940395355224609375, m1);
    vec2 param_3 = mid;
    col = mix(col * 0.7200000286102294921875, mix(col, mix(vec3(0.23999999463558197021484375, 0.2599999904632568359375, 0.23999999463558197021484375), vec3(0.4199999868869781494140625, 0.36000001430511474609375, 0.2800000011920928955078125), vec3(hash(param_3))), vec3(0.319999992847442626953125)) * (0.75 + (0.5 * peb)), vec3(0.75));
    float ca = 1.0;
    for (int i = 0; i < 2; i++)
    {
        vec2 param_4 = q;
        float param_5 = 0.60000002384185791015625 + (1.2999999523162841796875 * float(i));
        vec2 u = (rot(param_4, param_5) * (10.0 + (5.0 * float(i)))) + ((vec2(0.100000001490116119384765625, 0.070000000298023223876953125) * T) * ((float(i) * 2.0) - 1.0));
        vec2 param_6 = (u * 0.800000011920928955078125) + vec2(T * 0.100000001490116119384765625);
        vec2 param_7 = ((u * 0.800000011920928955078125) + vec2(7.0)) - vec2(T * 0.0900000035762786865234375);
        u += (vec2(_noise(param_6), _noise(param_7)) * 0.60000002384185791015625);
        vec2 param_8 = u;
        ca *= (pow(1.0 - abs((_noise(param_8) * 2.0) - 1.0), 2.400000095367431640625) + 0.119999997317790985107421875);
    }
    float beam = exp((-dot(q - vec2(-0.25, 0.2199999988079071044921875), q - vec2(-0.25, 0.2199999988079071044921875))) * 1.7000000476837158203125);
    col += ((_1920.c2.xyz * min(ca, 0.85000002384185791015625)) * (0.2199999988079071044921875 + (0.62000000476837158203125 * beam)));
    col += ((_1920.c2.xyz * 0.100000001490116119384765625) * beam);
    vec2 so = vec2(0.02999999932944774627685546875, -0.039999999105930328369140625);
    float sh = 0.0;
    for (int i_1 = 0; i_1 < 7; i_1++)
    {
        sh = max(sh, smoothstep(0.02999999932944774627685546875, -0.02999999932944774627685546875, length((q - so) - _12710[i_1]) - _12717[i_1]));
    }
    col *= (1.0 - (0.519999980926513671875 * sh));
    vec3 deep = mix(_1920.c0.xyz, _1920.c1.xyz, vec3(0.60000002384185791015625));
    for (int k = 0; k < 6; k++)
    {
        float s = float(k) + 1.0;
        float L = 0.20999999344348907470703125 + (0.02999999932944774627685546875 * mod(s * 1.7000000476837158203125, 3.0));
        vec2 c_1 = vec2((-0.100000001490116119384765625) + (0.2599999904632568359375 * sin(s * 2.099999904632568359375)), 0.0199999995529651641845703125 + (0.100000001490116119384765625 * cos(s * 1.2999999523162841796875)));
        vec2 R = vec2(0.4000000059604644775390625 + (0.07999999821186065673828125 * sin(s * 3.0)), 0.20000000298023223876953125 + (0.0599999986588954925537109375 * cos(s * 2.0)));
        float sp = ((mod(s, 2.0) < 0.5) ? (-1.0) : 1.0) * (0.0599999986588954925537109375 + (0.01200000010430812835693359375 * mod(s, 3.0)));
        float a = (T * sp) + (s * 2.400000095367431640625);
        vec2 pos = c_1 + vec2(cos(a) * R.x, (sin(a) * R.y) + (0.02999999932944774627685546875 * sin(a * 2.0)));
        vec2 vel = normalize(vec2((-sin(a)) * R.x, (cos(a) * R.y) + (0.0599999986588954925537109375 * cos(a * 2.0))) * sign(sp));
        vec2 r = (q - pos) - (so * 0.800000011920928955078125);
        vec2 e = vec2(dot(r, vel) / (L * 0.519999980926513671875), dot(r, vec2(-vel.y, vel.x)) / (L * 0.12999999523162841796875));
        col *= (1.0 - (0.449999988079071044921875 * exp((-dot(e, e)) * 1.60000002384185791015625)));
        vec3 before = col;
        vec3 param_9 = col;
        vec2 param_10 = q;
        float param_11 = T;
        float param_12 = s;
        float param_13 = L;
        vec2 param_14 = c_1;
        vec2 param_15 = R;
        float param_16 = sp;
        koi(param_9, param_10, param_11, param_12, param_13, param_14, param_15, param_16);
        col = param_9;
        if (k < 3)
        {
            col = mix(before, col, vec3(0.86000001430511474609375));
        }
    }
    for (int i_2 = 0; i_2 < 4; i_2++)
    {
        float per = 7.0 + float(i_2);
        float n = floor((T / per) + (float(i_2) * 0.37000000476837158203125));
        float t = fract((T / per) + (float(i_2) * 0.37000000476837158203125));
        vec2 param_17 = vec2(n, float(i_2) + 40.0);
        vec2 c_2 = (hash2(param_17) - vec2(0.5)) * vec2(1.39999997615814208984375, 0.800000011920928955078125);
        float d_1 = length(q - c_2);
        float w = d_1 - (t * 0.23999999463558197021484375);
        col += (((((vec3(0.75, 0.949999988079071044921875, 0.949999988079071044921875) * sin(w * 190.0)) * exp(((-w) * w) * 2600.0)) * (1.0 - t)) * 0.17000000178813934326171875) * smoothstep(0.0, 0.0500000007450580596923828125, t));
    }
    vec2 param_18 = (q * vec2(2.400000095367431640625, 4.19999980926513671875)) + vec2(T * 0.0199999995529651641845703125, 3.0);
    float _13010 = fbm(param_18);
    float sheen = _13010;
    col = mix(col, mix(_1920.c2.xyz, vec3(0.85000002384185791015625, 0.949999988079071044921875, 1.0), vec3(0.449999988079071044921875)), vec3(smoothstep(0.560000002384185791015625, 0.86000001430511474609375, sheen) * 0.20000000298023223876953125));
    for (int i_3 = 0; i_3 < 7; i_3++)
    {
        vec2 p = (q - _12710[i_3]) - (vec2(sin((T * 0.300000011920928955078125) + float(i_3)), cos((T * 0.2599999904632568359375) + (float(i_3) * 2.0))) * 0.0040000001899898052215576171875);
        float r_1 = _12717[i_3];
        vec2 param_19 = vec2(float(i_3), 3.0);
        float a_1 = hash(param_19) * 6.283185482025146484375;
        vec2 param_20 = p;
        float param_21 = r_1;
        float param_22 = a_1;
        float _13072 = padD(param_20, param_21, param_22);
        float d_2 = _13072;
        if (d_2 > 0.0199999995529651641845703125)
        {
            continue;
        }
        vec2 param_23 = p;
        float param_24 = a_1;
        vec2 l = rot(param_23, param_24);
        float an = atan(l.y, l.x);
        float rr = length(l) / r_1;
        float vein = smoothstep(0.100000001490116119384765625, 0.0, (abs(fract(((an * 11.0) / 6.283185482025146484375) + 0.5) - 0.5) * rr) * 1.7000000476837158203125) * smoothstep(1.0, 0.699999988079071044921875, rr);
        vec2 param_25 = (l * 26.0) + vec2(float(i_3));
        float _13120 = fbm(param_25);
        vec3 g = mix(vec3(0.0500000007450580596923828125, 0.189999997615814208984375, 0.119999997317790985107421875), vec3(0.23999999463558197021484375, 0.4600000083446502685546875, 0.189999997615814208984375), vec3(clamp((0.4199999868869781494140625 + (0.89999997615814208984375 * (_13120 - 0.5))) + ((0.300000011920928955078125 * dot(normalize(p + vec2(9.9999997473787516355514526367188e-05)), vec2(-0.60000002384185791015625, 0.699999988079071044921875))) * rr), 0.0, 1.0)));
        g = mix(g, vec3(0.4199999868869781494140625, 0.60000002384185791015625, 0.300000011920928955078125), vec3(vein * 0.5));
        g = mix(g, vec3(0.4199999868869781494140625, 0.20000000298023223876953125, 0.1500000059604644775390625), vec3(smoothstep(0.89999997615814208984375, 1.0, rr) * 0.60000002384185791015625));
        vec2 param_26 = (l * 17.0) + vec2(4.0);
        g += ((vec3(0.11200000345706939697265625, 0.143999993801116943359375, 0.11200000345706939697265625) * smoothstep(0.550000011920928955078125, 0.89999997615814208984375, _noise(param_26))) * (1.0 - rr));
        vec3 param_27 = col;
        vec3 param_28 = g;
        float param_29 = d_2;
        lay(param_27, param_28, param_29);
        col = param_27;
        vec2 w_1 = p - (vec2(cos(a_1 + 2.0), sin(a_1 + 2.0)) * (r_1 * 0.4199999868869781494140625));
        float wr = r_1 * 0.054999999701976776123046875;
        vec3 param_30 = col;
        vec3 param_31 = (g * 1.4500000476837158203125) + vec3(0.100000001490116119384765625 * smoothstep(-wr, wr, -w_1.y));
        float param_32 = length(w_1) - wr;
        lay(param_30, param_31, param_32);
        col = param_30;
        col += vec3(exp((-dot(w_1 - (vec2(-0.3499999940395355224609375, 0.4000000059604644775390625) * wr), w_1 - (vec2(-0.3499999940395355224609375, 0.4000000059604644775390625) * wr))) / ((wr * wr) * 0.0500000007450580596923828125)) * 0.800000011920928955078125);
    }
    vec2 _13248;
    float _13354;
    for (int f = 0; f < 3; f++)
    {
        if (f == 0)
        {
            _13248 = vec2(0.545000016689300537109375, 0.2249999940395355224609375);
        }
        else
        {
            bvec2 _13259 = bvec2(f == 1);
            _13248 = vec2(_13259.x ? vec2(-0.61000001430511474609375, -0.25).x : vec2(0.795000016689300537109375, 0.16500000655651092529296875).x, _13259.y ? vec2(-0.61000001430511474609375, -0.25).y : vec2(0.795000016689300537109375, 0.16500000655651092529296875).y);
        }
        vec2 p_1 = q - _13248;
        float S = (f == 2) ? 0.0419999994337558746337890625 : 0.070000000298023223876953125;
        if (length(p_1) > (S * 1.2999999523162841796875))
        {
            continue;
        }
        col *= (1.0 - (0.3499999940395355224609375 * smoothstep(S * 1.25, S * 0.60000002384185791015625, length(p_1 - vec2(0.006000000052154064178466796875, -0.00999999977648258209228515625)))));
        for (int k_1 = 0; k_1 < 4; k_1++)
        {
            float z = float(k_1);
            float n_1 = 9.0 - z;
            float R_1 = S * (1.0 - (0.2150000035762786865234375 * z));
            float a_2 = (atan(p_1.y, p_1.x) + (z * 0.37000000476837158203125)) + float(f);
            float ca2 = ((((floor((a_2 / 6.283185482025146484375) * n_1) + 0.5) * 6.283185482025146484375) / n_1) - (z * 0.37000000476837158203125)) - float(f);
            for (int e_1 = -1; e_1 <= 1; e_1 += 2)
            {
                if (e_1 > 0)
                {
                    _13354 = 0.0;
                }
                else
                {
                    _13354 = (6.283185482025146484375 / n_1) * sign((((a_2 / 6.283185482025146484375) * n_1) - floor((a_2 / 6.283185482025146484375) * n_1)) - 0.5);
                }
                float ang = (ca2 + (((float(e_1) * 0.5) + 0.5) * 0.0)) + _13354;
                vec2 l_1 = vec2(dot(p_1, vec2(cos(ang), sin(ang))), dot(p_1, vec2(-sin(ang), cos(ang))));
                float u_1 = l_1.x / R_1;
                float w_2 = (((R_1 * 0.2700000107288360595703125) * sin(clamp(u_1, 0.0, 1.0) * 3.0)) * (1.0 - (0.180000007152557373046875 * u_1))) + (R_1 * 0.0199999995529651641845703125);
                float d_3 = max(abs(l_1.y) - w_2, max(-u_1, u_1 - 1.0) * R_1);
                vec3 c_3 = mix(vec3(1.0, 0.930000007152557373046875, 0.920000016689300537109375), vec3(0.930000007152557373046875, 0.4199999868869781494140625, 0.62000000476837158203125), vec3(pow(clamp(u_1, 0.0, 1.0), 1.60000002384185791015625) * (0.949999988079071044921875 - (0.1599999964237213134765625 * z))));
                c_3 *= ((0.660000026226043701171875 + (0.3400000035762786865234375 * smoothstep(1.0, 0.0, abs(l_1.y) / max(w_2, 9.9999997473787516355514526367188e-05)))) + (0.100000001490116119384765625 * z));
                c_3 *= (0.920000016689300537109375 + (0.07999999821186065673828125 * sin((l_1.y / R_1) * 90.0)));
                c_3 *= (0.839999973773956298828125 + (0.20000000298023223876953125 * dot(vec2(cos(ang), sin(ang)), vec2(-0.60000002384185791015625, 0.699999988079071044921875))));
                vec3 param_33 = col;
                vec3 param_34 = c_3;
                float param_35 = d_3;
                lay(param_33, param_34, param_35);
                col = param_33;
            }
        }
        float cd = length(p_1) - (S * 0.17000000178813934326171875);
        vec2 param_36 = p_1 * 420.0;
        vec3 param_37 = col;
        vec3 param_38 = mix(vec3(0.959999978542327880859375, 0.660000026226043701171875, 0.1599999964237213134765625), vec3(1.0, 0.87999999523162841796875, 0.4199999868869781494140625), vec3(step(0.5, _noise(param_36))));
        float param_39 = cd;
        lay(param_37, param_38, param_39);
        col = param_37;
    }
    return col;
}

vec3 sOwl(vec2 q, float T)
{
    vec2 mp = vec2(0.17000000178813934326171875, 0.085000000894069671630859375);
    vec3 col = mix(mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.550000011920928955078125)), _1920.c1.xyz, vec3(smoothstep(-0.300000011920928955078125, 0.100000001490116119384765625, q.y)));
    col = mix(col, _1920.c0.xyz, vec3(smoothstep(0.0, 0.75, length(q - mp))));
    vec2 param = q;
    float param_1 = T;
    col += ((starField(param, param_1) * smoothstep(-0.100000001490116119384765625, 0.20000000298023223876953125, q.y)) * 0.800000011920928955078125);
    vec3 param_2 = col;
    vec2 param_3 = q - mp;
    float param_4 = 0.2849999964237213134765625;
    vec3 param_5 = mix(_1920.c3.xyz, vec3(1.0), vec3(0.3499999940395355224609375));
    vec3 _13566 = moonAt(param_2, param_3, param_4, param_5);
    col = _13566;
    vec2 param_6 = vec2((q.x * 1.5) + (T * 0.006000000052154064178466796875), (q.y * 7.0) + 5.0);
    float _13580 = fbm(param_6);
    float cn = _13580;
    vec2 param_7 = vec2((q.x * 1.5) + (T * 0.006000000052154064178466796875), (q.y * 7.0) + 5.30000019073486328125);
    float _13594 = fbm(param_7);
    float cu = _13594;
    col = mix(col, mix(mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.449999988079071044921875)), mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.699999988079071044921875)), vec3(clamp(0.449999988079071044921875 + ((cn - cu) * 3.0), 0.0, 1.0))), vec3(smoothstep(0.5, 0.7200000286102294921875, cn) * 0.579999983310699462890625));
    int _13630 = (q.y < (-0.46200001239776611328125)) ? 3 : 0;
    for (int i = _13630; i < 4; i++)
    {
        float z = float(i) / 3.0;
        float H = 0.100000001490116119384765625 + (0.14000000059604644775390625 * z);
        vec2 param_8 = vec2((q.x * 1.7999999523162841796875) + (float(i) * 5.0), 2.0);
        float g = (((-0.2199999988079071044921875) - (0.25 * z)) + (0.0500000007450580596923828125 * _noise(param_8))) + ((0.0500000007450580596923828125 * z) * abs(q.x));
        vec2 param_9 = vec2(q.x * 14.0, float(i));
        vec2 param_10 = q;
        float param_11 = g;
        float param_12 = H * 0.319999992847442626953125;
        float param_13 = H;
        float param_14 = 31.0 + float(i);
        vec2 param_15 = q + vec2(H * 0.14000000059604644775390625);
        float param_16 = g - (H * 0.0599999986588954925537109375);
        float param_17 = H * 0.37999999523162841796875;
        float param_18 = H * 0.89999997615814208984375;
        float param_19 = 41.0 + float(i);
        float d = min(((q.y - g) - (H * 0.20000000298023223876953125)) - (0.0199999995529651641845703125 * _noise(param_9)), min(spruceRow(param_10, param_11, param_12, param_13, param_14), spruceRow(param_15, param_16, param_17, param_18, param_19)));
        vec3 hz = mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.62000000476837158203125));
        vec3 tc = mix(mix(hz, _1920.c1.xyz, vec3(0.550000011920928955078125)), _1920.c0.xyz * 0.550000011920928955078125, vec3(pow(0.1500000059604644775390625 + (0.85000002384185791015625 * z), 0.800000011920928955078125)));
        vec2 param_20 = vec2((q.x * 2.5) - (T * 0.01400000043213367462158203125), (q.y * 7.0) + (float(i) * 3.0));
        float _13781 = fbm3(param_20);
        tc = mix(tc, hz, vec3((smoothstep(g + (H * 0.699999988079071044921875), g - (H * 0.4000000059604644775390625), q.y) * (0.3499999940395355224609375 + (0.699999988079071044921875 * _13781))) * (1.0 - (0.60000002384185791015625 * z))));
        vec3 param_21 = col;
        vec3 param_22 = tc;
        float param_23 = d;
        lay(param_21, param_22, param_23);
        col = param_21;
    }
    float bx = q.x + 0.949999988079071044921875;
    float cy = (((-0.1550000011920928955078125) + (0.0350000001490116119384765625 * sin((bx * 2.599999904632568359375) + 0.4000000059604644775390625))) + (0.00999999977648258209228515625 * sin(bx * 11.0))) + (0.0500000007450580596923828125 * smoothstep(0.89999997615814208984375, 1.7000000476837158203125, bx));
    float bw = (0.02999999932944774627685546875 * pow(clamp(1.0 - (bx / 1.7200000286102294921875), 0.0, 1.0), 0.75)) + 0.0024999999441206455230712890625;
    vec2 param_24 = vec2(bx * 32.0, 1.0);
    float bd = max(abs(q.y - cy) - (bw * (0.920000016689300537109375 + (0.2199999988079071044921875 * _noise(param_24)))), bx - 1.7000000476837158203125);
    float leaves = 1.0;
    vec3 lc = vec3(0.0);
    if (abs(q.y - cy) < 0.23999999463558197021484375)
    {
        for (int i_1 = 0; i_1 < 9; i_1++)
        {
            float x0 = 0.100000001490116119384765625 + (0.185000002384185791015625 * float(i_1));
            bool _13879 = bx < (x0 - 0.0599999986588954925537109375);
            bool _13887;
            if (!_13879)
            {
                _13887 = bx > (x0 + 0.23999999463558197021484375);
            }
            else
            {
                _13887 = _13879;
            }
            if (_13887)
            {
                continue;
            }
            vec2 param_25 = vec2(float(i_1), 88.0);
            vec2 h = hash2(param_25);
            float y0 = (((-0.1550000011920928955078125) + (0.0350000001490116119384765625 * sin((x0 * 2.599999904632568359375) + 0.4000000059604644775390625))) + (0.00999999977648258209228515625 * sin(x0 * 11.0))) + (0.0500000007450580596923828125 * smoothstep(0.89999997615814208984375, 1.7000000476837158203125, x0));
            if (abs(x0 - 1.12999999523162841796875) < 0.100000001490116119384765625)
            {
                continue;
            }
            float sg = (h.x > 0.449999988079071044921875) ? 1.0 : (-1.0);
            vec2 a = vec2(x0 - 0.949999988079071044921875, y0);
            vec2 b = a + vec2(0.100000001490116119384765625 + (0.070000000298023223876953125 * h.y), sg * (0.054999999701976776123046875 + (0.07500000298023223876953125 * h.y)));
            vec2 mpt = mix(a, b, vec2(0.5)) + vec2(0.0, sg * (-0.01200000010430812835693359375));
            vec2 param_26 = q;
            vec2 param_27 = a;
            vec2 param_28 = mpt;
            float param_29 = 0.007000000216066837310791015625;
            float param_30 = 0.0040000001899898052215576171875;
            vec2 param_31 = q;
            vec2 param_32 = mpt;
            vec2 param_33 = b;
            float param_34 = 0.0040000001899898052215576171875;
            float param_35 = 0.00120000005699694156646728515625;
            float param_36 = bd;
            float param_37 = min(tcap(param_26, param_27, param_28, param_29, param_30), tcap(param_31, param_32, param_33, param_34, param_35));
            float param_38 = 0.006000000052154064178466796875;
            bd = smin(param_36, param_37, param_38);
            for (int k = 0; k < 6; k++)
            {
                vec2 param_39 = vec2((float(i_1) * 7.0) + float(k), 99.0);
                vec2 r = hash2(param_39);
                vec2 o = mix(a, b, vec2(0.25 + ((0.800000011920928955078125 * float(k)) / 5.0)));
                float an = (((((k % 2) == 0) ? 1.0 : (-1.0)) * (0.64999997615814208984375 + (0.5 * r.x))) + (sg * 0.5)) + (0.0599999986588954925537109375 * sin((T * 0.699999988079071044921875) + (r.y * 9.0)));
                vec2 param_40 = q - o;
                float param_41 = -an;
                vec2 l = rot(param_40, param_41);
                float L = 0.02999999932944774627685546875 + (0.01400000043213367462158203125 * r.y);
                float u = l.x / L;
                float d_1 = max(abs(l.y) - (((L * 0.2599999904632568359375) * sin(clamp(u, 0.0, 1.0) * 3.0)) * (1.0 - (0.25 * u))), max(-l.x, l.x - L));
                if (d_1 < leaves)
                {
                    leaves = d_1;
                    lc = mix(vec3(0.0599999986588954925537109375, 0.100000001490116119384765625, 0.0900000035762786865234375), vec3(0.23999999463558197021484375, 0.2700000107288360595703125, 0.12999999523162841796875), vec3((0.3499999940395355224609375 + (0.5 * r.x)) + (0.25 * sign(l.y)))) * (1.0 - (0.4000000059604644775390625 * smoothstep(0.00120000005699694156646728515625, 0.0, abs(l.y))));
                }
            }
        }
    }
    float bv = (q.y - cy) / max(bw, 0.00200000009499490261077880859375);
    float _14124;
    if (bd < 0.0040000001899898052215576171875)
    {
        vec2 param_42 = vec2(bx * 14.0, q.y * 130.0);
        float _14134 = fbm(param_42);
        _14124 = 0.5 + (0.949999988079071044921875 * _14134);
    }
    else
    {
        _14124 = 1.0;
    }
    vec3 bark = mix(vec3(0.0500000007450580596923828125, 0.0379999987781047821044921875, 0.04500000178813934326171875), vec3(0.2700000107288360595703125, 0.189999997615814208984375, 0.1500000059604644775390625), vec3(clamp(0.3499999940395355224609375 + (0.4199999868869781494140625 * bv), 0.0, 1.0))) * _14124;
    bark += (((mix(_1920.c3.xyz, vec3(1.0), vec3(0.20000000298023223876953125)) * 0.3400000035762786865234375) * smoothstep(0.449999988079071044921875, 1.0, bv)) * exp((-abs(q.x - mp.x)) * 2.2000000476837158203125));
    vec3 param_43 = col;
    vec3 param_44 = bark;
    float param_45 = bd;
    lay(param_43, param_44, param_45);
    col = param_43;
    vec3 param_46 = col;
    vec3 param_47 = lc + (((_1920.c3.xyz * 0.119999997317790985107421875) * exp(min(leaves, 0.0) * 300.0)) * exp((-length(q - mp)) * 2.0));
    float param_48 = leaves;
    lay(param_46, param_47, param_48);
    col = param_46;
    float os = 0.2849999964237213134765625;
    vec2 p = (q - vec2(0.180000007152557373046875, -0.1500000059604644775390625)) / vec2(os);
    bool _14207 = abs(p.x) < 0.4199999868869781494140625;
    bool _14213;
    if (_14207)
    {
        _14213 = p.y > (-0.3499999940395355224609375);
    }
    else
    {
        _14213 = _14207;
    }
    bool _14219;
    if (_14213)
    {
        _14219 = p.y < 1.12000000476837158203125;
    }
    else
    {
        _14219 = _14213;
    }
    if (_14219)
    {
        float px = AA / os;
        float br = 1.0 + (0.01200000010430812835693359375 * sin(T * 1.0));
        float turn = 0.02999999932944774627685546875 * sin(T * 0.17000000178813934326171875);
        vec2 param_49 = p;
        vec2 param_50 = vec2(0.0, 0.100000001490116119384765625);
        vec2 param_51 = vec2(0.0, -0.20000000298023223876953125);
        float param_52 = 0.0949999988079071044921875;
        float param_53 = 0.070000000298023223876953125;
        float tl = tcap(param_49, param_50, param_51, param_52, param_53);
        vec3 tc_1 = mix(vec3(0.119999997317790985107421875, 0.07999999821186065673828125, 0.070000000298023223876953125), vec3(0.319999992847442626953125, 0.2199999988079071044921875, 0.1500000059604644775390625), vec3(step(0.5, fract(p.y * 13.0)))) * (0.75 + (0.25 * step(0.119999997317790985107421875, fract(p.x * 20.0))));
        if (bd > 0.0)
        {
            col = mix(col, tc_1 * 0.75, vec3(smoothstep(px, -px, tl)));
        }
        vec2 param_54 = vec2(p.x * 46.0, p.y * 40.0);
        float fur = 0.00999999977648258209228515625 * (_noise(param_54) - 0.5);
        vec2 param_55 = p - vec2(0.0, 0.3849999904632568359375);
        vec2 param_56 = vec2(0.2479999959468841552734375 * br, 0.4000000059604644775390625);
        float body = ell(param_55, param_56);
        vec2 hp = p - vec2(turn, 0.75499999523162841796875);
        vec2 param_57 = hp;
        vec2 param_58 = vec2(0.23199999332427978515625, 0.185000002384185791015625);
        vec2 param_59 = hp;
        vec2 param_60 = vec2(-0.12999999523162841796875, 0.100000001490116119384765625);
        vec2 param_61 = vec2(-0.20499999821186065673828125, 0.2619999945163726806640625);
        float param_62 = 0.054999999701976776123046875;
        float param_63 = 0.0040000001899898052215576171875;
        vec2 param_64 = hp;
        vec2 param_65 = vec2(0.12999999523162841796875, 0.100000001490116119384765625);
        vec2 param_66 = vec2(0.20499999821186065673828125, 0.2619999945163726806640625);
        float param_67 = 0.054999999701976776123046875;
        float param_68 = 0.0040000001899898052215576171875;
        float param_69 = ell(param_57, param_58);
        float param_70 = min(tcap(param_59, param_60, param_61, param_62, param_63), tcap(param_64, param_65, param_66, param_67, param_68));
        float param_71 = 0.0350000001490116119384765625;
        float head = smin(param_69, param_70, param_71);
        float param_72 = body;
        float param_73 = head;
        float param_74 = 0.0599999986588954925537109375;
        float d_2 = smin(param_72, param_73, param_74) + fur;
        vec2 f = vec2(p.x * 15.0, p.y * 17.0);
        f.x += (0.5 * mod(floor(f.y), 2.0));
        vec2 ff = fract(f) - vec2(0.5);
        vec2 param_75 = floor(f);
        float hh = hash(param_75);
        float sc = smoothstep(0.519999980926513671875, 0.3400000035762786865234375, length((ff * vec2(1.0, 0.85000002384185791015625)) + vec2(0.0, -0.100000001490116119384765625)));
        vec3 o_1 = mix(vec3(0.2599999904632568359375, 0.1599999964237213134765625, 0.100000001490116119384765625), vec3(0.7400000095367431640625, 0.540000021457672119140625, 0.3400000035762786865234375), vec3(sc * (0.7200000286102294921875 + (0.2800000011920928955078125 * hh))));
        o_1 = mix(o_1, vec3(0.1500000059604644775390625, 0.085000000894069671630859375, 0.0599999986588954925537109375), vec3((smoothstep(0.12999999523162841796875, 0.02999999932944774627685546875, abs(ff.x)) * step(ff.y, 0.25)) * 0.75));
        for (int k_1 = 0; k_1 < 2; k_1++)
        {
            float sg_1 = (k_1 == 0) ? 1.0 : (-1.0);
            vec2 w = vec2((p.x * sg_1) - 0.20499999821186065673828125, p.y - 0.3650000095367431640625);
            vec2 param_76 = w;
            float param_77 = 0.12999999523162841796875;
            vec2 param_78 = rot(param_76, param_77);
            vec2 param_79 = vec2(0.104999996721744537353515625, 0.314999997615814208984375);
            float wd = ell(param_78, param_79);
            vec2 g_1 = vec2((w.x * 11.0) + (w.y * 2.0), w.y * 14.0);
            g_1.x += (0.5 * mod(floor(g_1.y), 2.0));
            vec2 gf = fract(g_1) - vec2(0.5);
            vec2 param_80 = floor(g_1);
            vec3 wc = mix(vec3(0.100000001490116119384765625, 0.064999997615814208984375, 0.054999999701976776123046875), vec3(0.4199999868869781494140625, 0.2800000011920928955078125, 0.180000007152557373046875), vec3(smoothstep(0.5, 0.25, length(gf - vec2(0.0, 0.100000001490116119384765625))) * (0.60000002384185791015625 + (0.4000000059604644775390625 * hash(param_80)))));
            wc = mix(wc, vec3(0.7200000286102294921875, 0.579999983310699462890625, 0.4199999868869781494140625), vec3(smoothstep(0.100000001490116119384765625, 0.039999999105930328369140625, length(gf - vec2(0.0500000007450580596923828125, -0.180000007152557373046875))) * 0.64999997615814208984375));
            o_1 = mix(o_1, wc, vec3(smoothstep(px * 2.0, (-px) * 2.0, wd)));
            o_1 *= (1.0 - ((0.4000000059604644775390625 * exp((-abs(wd)) * 60.0)) * step(0.0, wd)));
        }
        float hk = smoothstep(px * 3.0, (-px) * 3.0, head + 0.01200000010430812835693359375);
        vec2 param_81 = vec2(hp.x * 60.0, hp.y * 22.0);
        vec3 crown = mix(vec3(0.1599999964237213134765625, 0.100000001490116119384765625, 0.07999999821186065673828125), vec3(0.4799999892711639404296875, 0.3300000131130218505859375, 0.20999999344348907470703125), vec3(_noise(param_81)));
        o_1 = mix(o_1, crown, vec3(hk));
        for (int k_2 = 0; k_2 < 2; k_2++)
        {
            float sg_2 = (k_2 == 0) ? 1.0 : (-1.0);
            vec2 e = hp - vec2(sg_2 * 0.093000002205371856689453125, 0.0);
            float r_1 = length(e * vec2(1.0, 0.939999997615814208984375));
            float an_1 = atan(e.y, e.x);
            vec2 param_82 = e * 40.0;
            vec3 fc = mix(vec3(0.86000001430511474609375, 0.699999988079071044921875, 0.4799999892711639404296875), vec3(0.4600000083446502685546875, 0.2899999916553497314453125, 0.180000007152557373046875), vec3(smoothstep(0.0500000007450580596923828125, 0.115000002086162567138671875, r_1))) * (0.800000011920928955078125 + (0.2199999988079071044921875 * sin((an_1 * 34.0) + (3.0 * _noise(param_82)))));
            o_1 = mix(o_1, fc, vec3(smoothstep(0.122000001370906829833984375, 0.11200000345706939697265625, r_1)));
            o_1 = mix(o_1, vec3(0.0900000035762786865234375, 0.054999999701976776123046875, 0.04500000178813934326171875), vec3(smoothstep(0.01400000043213367462158203125, 0.0040000001899898052215576171875, abs(r_1 - 0.120999999344348907470703125)) * 0.85000002384185791015625));
        }
        vec2 param_83 = vec2(abs(hp.x), hp.y);
        vec2 param_84 = vec2(0.02199999988079071044921875, 0.02999999932944774627685546875);
        vec2 param_85 = vec2(0.185000002384185791015625, 0.1500000059604644775390625);
        float param_86 = 0.01400000043213367462158203125;
        float param_87 = 0.0199999995529651641845703125;
        float brow = tcap(param_83, param_84, param_85, param_86, param_87);
        vec2 param_88 = hp * 90.0;
        o_1 = mix(o_1, vec3(0.87999999523162841796875, 0.7599999904632568359375, 0.579999983310699462890625) * (0.75 + (0.300000011920928955078125 * _noise(param_88))), vec3(smoothstep(0.008000000379979610443115234375, -0.008000000379979610443115234375, brow)));
        float vol = clamp((-d_2) / 0.17000000178813934326171875, 0.0, 1.0);
        o_1 *= (mix((_1920.c2.xyz * 1.14999997615814208984375) + vec3(0.100000001490116119384765625), vec3(0.819999992847442626953125, 0.800000011920928955078125, 0.86000001430511474609375), vec3(0.449999988079071044921875)) * (0.4199999868869781494140625 + (0.62000000476837158203125 * vol)));
        o_1 += ((mix(_1920.c3.xyz, vec3(1.0), vec3(0.3499999940395355224609375)) * exp(d_2 * 46.0)) * 0.550000011920928955078125);
        float bl = smoothstep(0.98500001430511474609375, 0.99800002574920654296875, sin(T * 0.550000011920928955078125));
        for (int k_3 = 0; k_3 < 2; k_3++)
        {
            float sg_3 = (k_3 == 0) ? 1.0 : (-1.0);
            vec2 e_1 = hp - vec2(sg_3 * 0.093000002205371856689453125, 0.0);
            float r_2 = length(e_1);
            vec3 ir = mix(vec3(1.0, 0.7200000286102294921875, 0.1599999964237213134765625), vec3(0.86000001430511474609375, 0.36000001430511474609375, 0.0500000007450580596923828125), vec3(smoothstep(0.017999999225139617919921875, 0.05200000107288360595703125, r_2))) * (0.87999999523162841796875 + (0.1599999964237213134765625 * sin(atan(e_1.y, e_1.x) * 22.0)));
            ir = mix(ir, vec3(0.0199999995529651641845703125), vec3(smoothstep(px, -px, r_2 - 0.02700000070035457611083984375)));
            ir = mix(ir, vec3(0.0500000007450580596923828125, 0.02999999932944774627685546875, 0.02999999932944774627685546875), vec3(smoothstep(0.0460000000894069671630859375, 0.05200000107288360595703125, r_2)));
            ir += vec3(exp((-dot(e_1 - vec2(0.0130000002682209014892578125, 0.01600000075995922088623046875), e_1 - vec2(0.0130000002682209014892578125, 0.01600000075995922088623046875))) / 5.9999998484272509813308715820312e-05) * 0.949999988079071044921875);
            ir = mix(ir, vec3(0.4000000059604644775390625, 0.2599999904632568359375, 0.17000000178813934326171875), vec3(smoothstep(px, -px, (0.054999999701976776123046875 - (0.10999999940395355224609375 * bl)) - e_1.y)));
            o_1 = mix(o_1, ir, vec3(smoothstep(px, -px, r_2 - 0.0529999993741512298583984375)));
        }
        vec2 param_89 = hp;
        vec2 param_90 = vec2(0.0, -0.02199999988079071044921875);
        vec2 param_91 = vec2(0.0, -0.08200000226497650146484375);
        float param_92 = 0.0240000002086162567138671875;
        float param_93 = 0.0040000001899898052215576171875;
        float bk = max(tcap(param_89, param_90, param_91, param_92, param_93), -1.0);
        o_1 = mix(o_1, mix(vec3(0.12999999523162841796875, 0.100000001490116119384765625, 0.100000001490116119384765625), vec3(0.519999980926513671875, 0.449999988079071044921875, 0.37999999523162841796875), vec3(smoothstep(-0.0199999995529651641845703125, 0.01200000010430812835693359375, hp.x))), vec3(smoothstep(px, -px, bk)));
        col = mix(col, o_1, vec3(smoothstep(px, -px, d_2)));
        for (int k_4 = 0; k_4 < 6; k_4++)
        {
            vec2 c = p - vec2(((float(k_4) - 2.5) * 0.039999999105930328369140625) + ((k_4 < 3) ? (-0.0350000001490116119384765625) : 0.0350000001490116119384765625), 0.004999999888241291046142578125);
            vec2 param_94 = c;
            vec2 param_95 = vec2(0.0, 0.0199999995529651641845703125);
            vec2 param_96 = vec2(0.0, -0.039999999105930328369140625);
            float param_97 = 0.0170000009238719940185546875;
            float param_98 = 0.0089999996125698089599609375;
            float cd = tcap(param_94, param_95, param_96, param_97, param_98);
            col = mix(col, mix(vec3(0.20000000298023223876953125, 0.14000000059604644775390625, 0.100000001490116119384765625), vec3(0.62000000476837158203125, 0.4600000083446502685546875, 0.2800000011920928955078125), vec3(clamp(0.60000002384185791015625 + (c.y * 12.0), 0.0, 1.0))), vec3(smoothstep(px, -px, cd)));
        }
    }
    return col;
}

void isle(inout vec3 col, vec2 q, inout vec2 at, vec2 s, float seed, vec2 sp, vec3 haze, float hk, float T, int kind)
{
    at.y += (0.008000000379979610443115234375 * sin((T * 0.119999997317790985107421875) + (seed * 3.0)));
    vec2 p = q - at;
    bool _14884 = abs(p.x) > (s.x * 1.25);
    bool _14894;
    if (!_14884)
    {
        _14894 = p.y > (s.x * 1.5);
    }
    else
    {
        _14894 = _14884;
    }
    bool _14905;
    if (!_14894)
    {
        _14905 = p.y < ((-s.y) * 3.2000000476837158203125);
    }
    else
    {
        _14905 = _14894;
    }
    if (_14905)
    {
        return;
    }
    float x = p.x / s.x;
    float lx = sign(sp.x - at.x);
    float wx = (p.x + ((s.x * 0.4600000083446502685546875) * lx)) - (0.0040000001899898052215576171875 * sin(p.y * 30.0));
    if (p.y < 0.0)
    {
        float fw = (s.x * 0.0500000007450580596923828125) * (1.0 - (p.y * 2.2000000476837158203125));
        float a = smoothstep(fw, fw * 0.20000000298023223876953125, abs(wx)) * smoothstep((-s.y) * 3.0, (-s.y) * 0.4000000059604644775390625, p.y);
        vec2 param = vec2((wx / s.x) * 90.0, (p.y * 24.0) + (T * 1.60000002384185791015625));
        col = mix(col, mix(vec3(0.920000016689300537109375, 0.959999978542327880859375, 1.0), _1920.c3.xyz, vec3(0.300000011920928955078125)), vec3((a * (0.300000011920928955078125 + (0.699999988079071044921875 * _noise(param)))) * (0.920000016689300537109375 - (hk * 0.699999988079071044921875))));
    }
    vec2 param_1 = vec2((x * 3.2000000476837158203125) + seed, 1.0);
    vec2 param_2 = vec2((x * 8.5) + (seed * 2.0), 4.0);
    vec2 param_3 = vec2((x * 21.0) + seed, 6.0);
    float th = ((_noise(param_1) * 0.550000011920928955078125) + (_noise(param_2) * 0.300000011920928955078125)) + (_noise(param_3) * 0.1500000059604644775390625);
    float lower = ((-s.y) * pow(max(1.0 - (x * x), 0.0), 0.7200000286102294921875)) * (0.550000011920928955078125 + (0.949999988079071044921875 * th));
    vec2 param_4 = vec2((x * 4.0) + seed, 9.0);
    float topy = (0.01200000010430812835693359375 * (_noise(param_4) - 0.5)) + ((s.x * 0.07500000298023223876953125) * (1.0 - (x * x)));
    float d = max(max(p.y - topy, lower - p.y), (abs(x) * s.x) - s.x);
    vec2 rp = ((p / vec2(s.y)) * vec2(3.599999904632568359375, 2.0)) + vec2(seed);
    float rk = 0.5;
    float rk2 = 0.5;
    if (d < 0.0040000001899898052215576171875)
    {
        vec2 param_5 = rp;
        rk = rockTex(param_5);
        vec2 param_6 = rp + vec2(0.100000001490116119384765625 * lx, 0.0900000035762786865234375);
        rk2 = rockTex(param_6);
    }
    float dep = clamp((topy - p.y) / s.y, 0.0, 2.0);
    float li = clamp((0.36000001430511474609375 + ((rk - rk2) * 3.400000095367431640625)) + ((0.36000001430511474609375 * x) * lx), 0.0, 1.0);
    vec3 r = mix(mix(_1920.c0.xyz, vec3(0.12999999523162841796875, 0.0900000035762786865234375, 0.100000001490116119384765625), vec3(0.5)), mix(vec3(0.62000000476837158203125, 0.4199999868869781494140625, 0.310000002384185791015625), _1920.c3.xyz, vec3(0.300000011920928955078125)), vec3(li * li)) * (0.519999980926513671875 + (0.85000002384185791015625 * rk));
    vec2 param_7 = vec2(x * 3.0, seed);
    r *= (0.87999999523162841796875 + (0.1599999964237213134765625 * sin(((p.y / s.y) * 24.0) + (5.0 * _noise(param_7)))));
    r = mix(r, haze, vec3(0.3499999940395355224609375 * smoothstep(0.300000011920928955078125, 1.39999997615814208984375, dep)));
    vec2 param_8 = vec2((x * 15.0) + seed, 3.0);
    vec2 param_9 = vec2(x * 5.0, seed);
    float turf = 0.100000001490116119384765625 + ((0.17000000178813934326171875 * _noise(param_8)) * _noise(param_9));
    vec2 param_10 = ((p / vec2(s.x)) * 15.0) + vec2(seed);
    float _15215 = fbm(param_10);
    vec3 gr = mix(vec3(0.070000000298023223876953125, 0.1500000059604644775390625, 0.0900000035762786865234375), vec3(0.4199999868869781494140625, 0.5, 0.180000007152557373046875), vec3(clamp((0.5 + ((0.36000001430511474609375 * x) * lx)) + (0.800000011920928955078125 * (_15215 - 0.5)), 0.0, 1.0)));
    r = mix(r, gr, vec3(smoothstep(turf + 0.02999999932944774627685546875, turf - 0.02999999932944774627685546875, dep)));
    vec3 param_11 = col;
    vec3 param_12 = mix(r, haze, vec3(hk));
    float param_13 = d;
    lay(param_11, param_12, param_13);
    col = param_11;
    vec2 param_14 = vec2(x * 60.0, seed);
    vec2 param_15 = vec2(x * 23.0, seed + 2.0);
    float gt = (p.y - topy) - (((s.x * 0.02999999932944774627685546875) * _noise(param_14)) * _noise(param_15));
    if (abs(x) < 0.9700000286102294921875)
    {
        vec3 param_16 = col;
        vec3 param_17 = mix(gr * 1.10000002384185791015625, haze, vec3(hk));
        float param_18 = max(gt, (topy - 0.0040000001899898052215576171875) - p.y);
        lay(param_16, param_17, param_18);
        col = param_16;
    }
    int n = (kind == 0) ? 7 : 3;
    float _15318;
    float _15323;
    float _15353;
    for (int i = 0; i < n; i++)
    {
        vec2 param_19 = vec2(float(i) + (seed * 5.0), 61.0);
        vec2 h = hash2(param_19);
        if (n == 7)
        {
            if (i < 4)
            {
                _15323 = (-0.86000001430511474609375) + (0.1550000011920928955078125 * float(i));
            }
            else
            {
                _15323 = 0.4199999868869781494140625 + (0.17000000178813934326171875 * float(i - 4));
            }
            _15318 = _15323;
        }
        else
        {
            _15318 = ((-0.449999988079071044921875) + (0.4199999868869781494140625 * float(i))) + (0.1500000059604644775390625 * h.x);
        }
        float tx = _15318;
        if (n == 7)
        {
            _15353 = 0.125 + (0.064999997615814208984375 * h.y);
        }
        else
        {
            _15353 = 0.2599999904632568359375 + (0.119999997317790985107421875 * h.y);
        }
        float S = s.x * _15353;
        vec2 t = p - vec2(tx * s.x, ((s.x * 0.07500000298023223876953125) * (1.0 - (tx * tx))) - 0.0030000000260770320892333984375);
        vec3 param_20 = col;
        vec3 param_21 = mix(vec3(0.17000000178813934326171875, 0.100000001490116119384765625, 0.07999999821186065673828125), haze, vec3(hk));
        float param_22 = ((abs(t.x - ((0.100000001490116119384765625 * t.y) * sin(seed + float(i)))) - (S * 0.07500000298023223876953125)) + (max(-t.y, 0.0) * 9.0)) + (max(t.y - (S * 1.2000000476837158203125), 0.0) * 9.0);
        lay(param_20, param_21, param_22);
        col = param_20;
        vec2 c = t - vec2(0.0, S * 1.35000002384185791015625);
        c.x += ((0.0199999995529651641845703125 * S) * sin((T * 0.60000002384185791015625) + float(i)));
        if (dot(c, c) > ((S * S) * 1.7999999523162841796875))
        {
            continue;
        }
        vec2 param_23 = ((c / vec2(S)) * 1.7000000476837158203125) + (h * 9.0);
        float _15470 = billow(param_23);
        float cl = length(c / vec2(1.0, 0.920000016689300537109375)) - (S * (0.660000026226043701171875 + (0.550000011920928955078125 * (_15470 - 0.449999988079071044921875))));
        vec2 param_24 = ((c / vec2(S)) * 2.400000095367431640625) + (h * 7.0);
        float _15486 = billow(param_24);
        float b1 = _15486;
        vec2 param_25 = (((c + (vec2(lx, 1.0) * (S * 0.100000001490116119384765625))) / vec2(S)) * 2.400000095367431640625) + (h * 7.0);
        float _15503 = billow(param_25);
        float b2 = _15503;
        float k = clamp((0.4199999868869781494140625 + ((b1 - b2) * 1.89999997615814208984375)) + (0.4000000059604644775390625 * dot(c / vec2(S), vec2(lx * 0.800000011920928955078125, 0.60000002384185791015625))), 0.0, 1.0);
        bool pink = h.x > 0.7200000286102294921875;
        bvec3 _15529 = bvec3(pink);
        vec3 dk = vec3(_15529.x ? vec3(0.3400000035762786865234375, 0.119999997317790985107421875, 0.2199999988079071044921875).x : vec3(0.0500000007450580596923828125, 0.12999999523162841796875, 0.100000001490116119384765625).x, _15529.y ? vec3(0.3400000035762786865234375, 0.119999997317790985107421875, 0.2199999988079071044921875).y : vec3(0.0500000007450580596923828125, 0.12999999523162841796875, 0.100000001490116119384765625).y, _15529.z ? vec3(0.3400000035762786865234375, 0.119999997317790985107421875, 0.2199999988079071044921875).z : vec3(0.0500000007450580596923828125, 0.12999999523162841796875, 0.100000001490116119384765625).z);
        bvec3 _15535 = bvec3(pink);
        vec3 lt = vec3(_15535.x ? vec3(1.0, 0.62000000476837158203125, 0.660000026226043701171875).x : vec3(0.519999980926513671875, 0.579999983310699462890625, 0.20000000298023223876953125).x, _15535.y ? vec3(1.0, 0.62000000476837158203125, 0.660000026226043701171875).y : vec3(0.519999980926513671875, 0.579999983310699462890625, 0.20000000298023223876953125).y, _15535.z ? vec3(1.0, 0.62000000476837158203125, 0.660000026226043701171875).z : vec3(0.519999980926513671875, 0.579999983310699462890625, 0.20000000298023223876953125).z);
        vec2 param_26 = (c / vec2(S)) * 16.0;
        vec3 param_27 = col;
        vec3 param_28 = mix(mix(dk, mix(lt, _1920.c3.xyz, vec3(0.180000007152557373046875)), vec3(k * k)) * (0.819999992847442626953125 + (0.3499999940395355224609375 * _noise(param_26))), haze, vec3(hk));
        float param_29 = cl;
        lay(param_27, param_28, param_29);
        col = param_27;
    }
    if (kind != 0)
    {
        return;
    }
    vec2 h_1 = p - vec2((-0.07999999821186065673828125) * s.x, s.x * 0.070000000298023223876953125);
    float U = s.x * 0.12999999523162841796875;
    h_1 /= vec2(U);
    float px = AA / U;
    float side = clamp(0.5 + ((0.5 * h_1.x) * lx), 0.0, 1.0);
    vec3 wl = mix(vec3(0.3400000035762786865234375, 0.2700000107288360595703125, 0.300000011920928955078125), vec3(0.980000019073486328125, 0.86000001430511474609375, 0.680000007152557373046875), vec3(side));
    vec2 param_30 = h_1 - vec2(0.4199999868869781494140625, 1.35000002384185791015625);
    vec2 param_31 = vec2(0.100000001490116119384765625, 0.300000011920928955078125);
    col = mix(col, vec3(0.300000011920928955078125, 0.180000007152557373046875, 0.1599999964237213134765625), vec3(smoothstep(px, -px, box(param_30, param_31))));
    vec2 param_32 = h_1 - vec2(0.0, 0.4199999868869781494140625);
    vec2 param_33 = vec2(0.7200000286102294921875, 0.4600000083446502685546875);
    col = mix(col, wl, vec3(smoothstep(px, -px, box(param_32, param_33))));
    float rf = max(max((abs(h_1.x) - 0.949999988079071044921875) + ((h_1.y - 0.800000011920928955078125) * 0.62000000476837158203125), 0.800000011920928955078125 - h_1.y), h_1.y - 1.5);
    col = mix(col, mix(vec3(0.319999992847442626953125, 0.100000001490116119384765625, 0.0900000035762786865234375), vec3(0.87999999523162841796875, 0.37999999523162841796875, 0.2199999988079071044921875), vec3(side)) * (0.7200000286102294921875 + (0.3499999940395355224609375 * smoothstep(0.0, 0.5, fract(h_1.y * 8.0)))), vec3(smoothstep(px, -px, rf)));
    vec2 param_34 = h_1 - vec2(0.0500000007450580596923828125, 0.300000011920928955078125);
    vec2 param_35 = vec2(0.12999999523162841796875, 0.319999992847442626953125);
    col = mix(col, vec3(0.300000011920928955078125, 0.1599999964237213134765625, 0.100000001490116119384765625), vec3(smoothstep(px, -px, box(param_34, param_35))));
    for (int i_1 = 0; i_1 < 2; i_1++)
    {
        vec2 w = h_1 - vec2((i_1 == 0) ? (-0.4199999868869781494140625) : 0.4699999988079071044921875, 0.4600000083446502685546875);
        vec2 param_36 = w;
        vec2 param_37 = vec2(0.12999999523162841796875, 0.1500000059604644775390625);
        col = mix(col, vec3(1.0, 0.819999992847442626953125, 0.4600000083446502685546875), vec3(smoothstep(px, -px, max(box(param_36, param_37), 0.02199999988079071044921875 - min(abs(w.x), abs(w.y))))));
    }
    vec2 m = (p - vec2(0.2249999940395355224609375 * s.x, s.x * 0.064999997615814208984375)) / vec2(U);
    float mw = mix(0.5, 0.3300000131130218505859375, clamp(m.y / 2.0, 0.0, 1.0));
    float ms = clamp(0.5 + (((0.550000011920928955078125 * m.x) / mw) * lx), 0.0, 1.0);
    vec2 param_38 = m * 5.0;
    float _15774 = fbm3(param_38);
    col = mix(col, mix(vec3(0.3300000131130218505859375, 0.2800000011920928955078125, 0.319999992847442626953125), vec3(1.0, 0.89999997615814208984375, 0.7400000095367431640625), vec3(ms)) * (0.86000001430511474609375 + (0.20000000298023223876953125 * _15774)), vec3(smoothstep(px, -px, max(abs(m.x) - mw, max(-m.y, m.y - 2.0)))));
    vec2 param_39 = m - vec2(0.0, 2.0);
    vec2 param_40 = vec2(0.4199999868869781494140625);
    float cp = max(ell(param_39, param_40), 2.0 - m.y);
    col = mix(col, mix(vec3(0.300000011920928955078125, 0.119999997317790985107421875, 0.100000001490116119384765625), vec3(0.800000011920928955078125, 0.4000000059604644775390625, 0.23999999463558197021484375), vec3(ms)), vec3(smoothstep(px, -px, cp)));
    vec2 param_41 = m - vec2(0.0, 0.2800000011920928955078125);
    vec2 param_42 = vec2(0.119999997317790985107421875, 0.300000011920928955078125);
    col = mix(col, vec3(0.25, 0.14000000059604644775390625, 0.100000001490116119384765625), vec3(smoothstep(px, -px, box(param_41, param_42))));
    col = mix(col, vec3(1.0, 0.819999992847442626953125, 0.4600000083446502685546875), vec3(smoothstep(px, -px, length(m - vec2(0.0, 1.14999997615814208984375)) - 0.100000001490116119384765625)));
    vec2 param_43 = m - vec2(0.0, 2.019999980926513671875);
    float param_44 = T * 0.300000011920928955078125;
    vec2 b = rot(param_43, param_44);
    for (int i_2 = 0; i_2 < 4; i_2++)
    {
        float arm = max(abs(b.y) - 0.02199999988079071044921875, max(-b.x, b.x - 1.35000002384185791015625));
        vec2 param_45 = b - vec2(0.819999992847442626953125, 0.12999999523162841796875);
        vec2 param_46 = vec2(0.5, 0.10999999940395355224609375);
        float sail = box(param_45, param_46);
        float grd = min(abs(fract(b.x * 7.0) - 0.5) / 7.0, abs(fract((b.y - 0.0199999995529651641845703125) * 9.0) - 0.5) / 9.0) - 0.01200000010430812835693359375;
        col = mix(col, vec3(0.980000019073486328125, 0.89999997615814208984375, 0.7599999904632568359375), vec3(smoothstep(px, -px, sail) * 0.800000011920928955078125));
        col = mix(col, vec3(0.2800000011920928955078125, 0.17000000178813934326171875, 0.119999997317790985107421875), vec3(smoothstep(px, -px, min(arm, max(sail, grd)))));
        b = vec2(b.y, -b.x);
    }
}

vec3 sIsles(vec2 q, float T)
{
    float hz = -0.20000000298023223876953125;
    vec2 sp = vec2(0.560000002384185791015625, 0.0199999995529651641845703125);
    float d = length(q - sp);
    float y = q.y - hz;
    vec3 col = mix(_1920.c3.xyz, _1920.c2.xyz, vec3(smoothstep(0.0, 0.319999992847442626953125, y)));
    if (q.y > (hz - 0.064999997615814208984375))
    {
        col = mix(col, _1920.c1.xyz, vec3(smoothstep(0.20000000298023223876953125, 0.7200000286102294921875, y)));
        col = min(col + (_1920.c3.xyz * ((0.439999997615814208984375 * exp((-d) * 4.400000095367431640625)) + (0.1500000059604644775390625 * exp((-d) * 1.60000002384185791015625)))), vec3(1.0, 0.910000026226043701171875, 0.7799999713897705078125));
        vec2 param = q;
        float param_1 = T;
        col += ((starField(param, param_1) * smoothstep(0.449999988079071044921875, 0.7200000286102294921875, y)) * 0.5);
        vec2 u = vec2((q.x * 2.2999999523162841796875) + (T * 0.0040000001899898052215576171875), q.y * 3.0);
        vec2 param_2 = u + vec2(2.0);
        float _16023 = billow(param_2);
        float cn = _16023;
        vec2 param_3 = (u + vec2(2.0)) + (normalize(sp - q) * 0.12999999523162841796875);
        float _16035 = billow(param_3);
        float cu = _16035;
        vec2 param_4 = vec2((q.x * 1.7000000476837158203125) + (T * 0.0030000000260770320892333984375), 8.0);
        float top = (0.0199999995529651641845703125 + (0.300000011920928955078125 * _noise(param_4))) + ((cn - 0.62000000476837158203125) * 0.2599999904632568359375);
        col = mix(col, mix(mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.699999988079071044921875)), mix(_1920.c3.xyz, vec3(1.0), vec3(0.25)), vec3(clamp((0.439999997615814208984375 + ((cn - cu) * 2.2999999523162841796875)) + (0.25 * exp((q.y - top) * 16.0)), 0.0, 1.0))), vec3(smoothstep(0.01200000010430812835693359375, -0.01200000010430812835693359375, q.y - top) * 0.7200000286102294921875));
        col = mix(col, vec3(1.17999994754791259765625, 1.10000002384185791015625, 0.949999988079071044921875), vec3(smoothstep(0.0379999987781047821044921875, 0.0350000001490116119384765625, d)));
    }
    vec3 haze = mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.5));
    vec3 param_5 = col;
    vec2 param_6 = q;
    vec2 param_7 = vec2(0.25, 0.23499999940395355224609375);
    vec2 param_8 = vec2(0.054999999701976776123046875, 0.0599999986588954925537109375);
    float param_9 = 3.0;
    vec2 param_10 = sp;
    vec3 param_11 = haze;
    float param_12 = 0.550000011920928955078125;
    float param_13 = T;
    int param_14 = 1;
    isle(param_5, param_6, param_7, param_8, param_9, param_10, param_11, param_12, param_13, param_14);
    col = param_5;
    vec3 param_15 = col;
    vec2 param_16 = q;
    vec2 param_17 = vec2(-0.704999983310699462890625, 0.24500000476837158203125);
    vec2 param_18 = vec2(0.07500000298023223876953125, 0.07999999821186065673828125);
    float param_19 = 5.0;
    vec2 param_20 = sp;
    vec3 param_21 = haze;
    float param_22 = 0.4799999892711639404296875;
    float param_23 = T;
    int param_24 = 1;
    isle(param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24);
    col = param_15;
    vec3 param_25 = col;
    vec2 param_26 = q;
    vec2 param_27 = vec2(0.73500001430511474609375, 0.180000007152557373046875);
    vec2 param_28 = vec2(0.070000000298023223876953125, 0.07500000298023223876953125);
    float param_29 = 8.0;
    vec2 param_30 = sp;
    vec3 param_31 = haze;
    float param_32 = 0.449999988079071044921875;
    float param_33 = T;
    int param_34 = 1;
    isle(param_25, param_26, param_27, param_28, param_29, param_30, param_31, param_32, param_33, param_34);
    col = param_25;
    vec3 s0 = mix(_1920.c1.xyz, _1920.c2.xyz, vec3(0.62000000476837158203125));
    vec3 s1 = _1920.c1.xyz * 0.7200000286102294921875;
    vec3 h = mix(_1920.c2.xyz, _1920.c3.xyz, vec3(0.660000026226043701171875));
    vec3 param_35 = col;
    vec2 param_36 = q;
    float param_37 = T;
    float param_38 = hz;
    vec2 param_39 = sp;
    vec3 param_40 = s0;
    vec3 param_41 = s1;
    vec3 param_42 = h;
    vec3 param_43 = _1920.c3.xyz;
    int param_44 = 0;
    int param_45 = 4;
    float param_46 = 29.0;
    vec3 _16210 = cloudSea(param_35, param_36, param_37, param_38, param_39, param_40, param_41, param_42, param_43, param_44, param_45, param_46);
    col = _16210;
    vec3 param_47 = col;
    vec2 param_48 = q;
    vec2 param_49 = vec2(0.430000007152557373046875, -0.0199999995529651641845703125);
    vec2 param_50 = vec2(0.12999999523162841796875, 0.119999997317790985107421875);
    float param_51 = 6.0;
    vec2 param_52 = sp;
    vec3 param_53 = haze;
    float param_54 = 0.20000000298023223876953125;
    float param_55 = T;
    int param_56 = 1;
    isle(param_47, param_48, param_49, param_50, param_51, param_52, param_53, param_54, param_55, param_56);
    col = param_47;
    vec3 param_57 = col;
    vec2 param_58 = q;
    vec2 param_59 = vec2(-0.189999997615814208984375, 0.00999999977648258209228515625);
    vec2 param_60 = vec2(0.310000002384185791015625, 0.2150000035762786865234375);
    float param_61 = 1.0;
    vec2 param_62 = sp;
    vec3 param_63 = haze;
    float param_64 = 0.039999999105930328369140625;
    float param_65 = T;
    int param_66 = 0;
    isle(param_57, param_58, param_59, param_60, param_61, param_62, param_63, param_64, param_65, param_66);
    col = param_57;
    float a = (q.x - 0.115000002086162567138671875) / 0.189999997615814208984375;
    if ((a > 0.0) && (a < 1.0))
    {
        float by = mix(0.00999999977648258209228515625 + (0.008000000379979610443115234375 * sin((T * 0.119999997317790985107421875) + 3.0)), (-0.0130000002682209014892578125) + (0.008000000379979610443115234375 * sin((T * 0.119999997317790985107421875) + 18.0)), a) - (((0.2199999988079071044921875 * a) * (1.0 - a)) * 0.4199999868869781494140625);
        float pl = max(abs(q.y - by) - 0.002199999988079071044921875, 0.000899999984540045261383056640625 - (abs(fract(q.x / 0.00650000013411045074462890625) - 0.5) * 0.00650000013411045074462890625));
        vec3 param_67 = col;
        vec3 param_68 = vec3(0.3400000035762786865234375, 0.20000000298023223876953125, 0.12999999523162841796875);
        float param_69 = pl;
        lay(param_67, param_68, param_69);
        col = param_67;
        vec3 param_70 = col;
        vec3 param_71 = vec3(0.300000011920928955078125, 0.180000007152557373046875, 0.119999997317790985107421875);
        float param_72 = min(abs((q.y - by) - 0.0170000009238719940185546875) - 0.0007999999797903001308441162109375, max(abs((q.y - by) - 0.0089999996125698089599609375) - 0.0089999996125698089599609375, (abs(fract(q.x / 0.01899999938905239105224609375) - 0.5) * 0.01899999938905239105224609375) - 0.000600000028498470783233642578125));
        lay(param_70, param_71, param_72);
        col = param_70;
    }
    vec3 param_73 = col;
    vec2 param_74 = q;
    float param_75 = T;
    float param_76 = hz;
    vec2 param_77 = sp;
    vec3 param_78 = s0;
    vec3 param_79 = s1;
    vec3 param_80 = h;
    vec3 param_81 = _1920.c3.xyz;
    int param_82 = 5;
    int param_83 = 8;
    float param_84 = 29.0;
    vec3 _16363 = cloudSea(param_73, param_74, param_75, param_76, param_77, param_78, param_79, param_80, param_81, param_82, param_83, param_84);
    col = _16363;
    vec3 param_85 = col;
    vec2 param_86 = q;
    float param_87 = T;
    vec2 param_88 = vec2(-0.449999988079071044921875, 0.300000011920928955078125);
    vec3 param_89 = _1920.c1.xyz * 0.699999988079071044921875;
    vec3 _16377 = birds(param_85, param_86, param_87, param_88, param_89);
    return _16377;
}

void main()
{
    AA = 0.001000000047497451305389404296875;
    ASP = 1.7799999713897705078125;
    vec2 uv = qt_TexCoord0;
    ASP = _1920.size.x / max(_1920.size.y, 1.0);
    vec2 q = vec2((uv.x - 0.5) * ASP, 0.5 - uv.y);
    AA = 1.0 / max(_1920.size.y, 1.0);
    float T = _1920.time;
    int m = int(_1920.mode + 0.5);
    vec3 col;
    if (m == 0)
    {
        vec2 param = q;
        float param_1 = T;
        col = sCastle(param, param_1);
    }
    else
    {
        if (m == 1)
        {
            vec2 param_2 = q;
            float param_3 = T;
            col = sWhale(param_2, param_3);
        }
        else
        {
            if (m == 2)
            {
                vec2 param_4 = q;
                float param_5 = T;
                col = sFox(param_4, param_5);
            }
            else
            {
                if (m == 3)
                {
                    vec2 param_6 = q;
                    float param_7 = T;
                    col = sShrooms(param_6, param_7);
                }
                else
                {
                    if (m == 4)
                    {
                        vec2 param_8 = q;
                        float param_9 = T;
                        col = sBalloons(param_8, param_9);
                    }
                    else
                    {
                        if (m == 5)
                        {
                            vec2 param_10 = q;
                            float param_11 = T;
                            col = sLighthouse(param_10, param_11);
                        }
                        else
                        {
                            if (m == 6)
                            {
                                vec2 param_12 = q;
                                float param_13 = T;
                                col = sCat(param_12, param_13);
                            }
                            else
                            {
                                if (m == 7)
                                {
                                    vec2 param_14 = q;
                                    float param_15 = T;
                                    col = sKoi(param_14, param_15);
                                }
                                else
                                {
                                    if (m == 8)
                                    {
                                        vec2 param_16 = q;
                                        float param_17 = T;
                                        col = sOwl(param_16, param_17);
                                    }
                                    else
                                    {
                                        vec2 param_18 = q;
                                        float param_19 = T;
                                        col = sIsles(param_18, param_19);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    col *= (1.0 + (0.07999999821186065673828125 * _1920.opt.w));
    vec2 p = vec2(q.x / ASP, q.y);
    col *= mix(1.0, 1.0 - (1.2000000476837158203125 * dot(p, p)), _1920.opt.y);
    col *= _1920.opt.z;
    vec2 param_20 = gl_FragCoord.xy;
    vec2 param_21 = gl_FragCoord.xy + vec2(17.299999237060546875);
    col += vec3(((hash(param_20) + hash(param_21)) - 1.0) / 255.0);
    fragColor = vec4(clamp(col, vec3(0.0), vec3(1.0)), 1.0) * _1920.qt_Opacity;
}

