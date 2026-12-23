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

uniform buf _347;

in vec2 qt_TexCoord0;
out vec4 fragColor;
float AA;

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

vec3 auroraSky(vec2 q, float T)
{
    vec3 col = mix(_347.c1.xyz, _347.c0.xyz, vec3(smoothstep(-0.100000001490116119384765625, 0.5, q.y)));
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
        float _435 = fbm(param_3);
        base += (0.02999999932944774627685546875 * (_435 - 0.5));
        float d = q.y - base;
        vec2 param_4 = vec2((q.x * 24.0) + (fi * 13.0), (T * 0.25) + fi);
        float _459 = fbm(param_4);
        float rays = 0.550000011920928955078125 + (0.449999988079071044921875 * _459);
        float curtain = (((smoothstep(-0.0599999986588954925537109375, 0.01200000010430812835693359375, d) * smoothstep(-0.0599999986588954925537109375, 0.0, d)) * exp((-max(d, 0.0)) * (7.0 - (fi * 1.5)))) * rays) * rays;
        vec3 cc = mix(_347.c2.xyz, _347.c3.xyz, vec3(clamp((d * 5.0) + (fi * 0.300000011920928955078125), 0.0, 1.0)));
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
    vec3 farc = mix(_347.c0.xyz, _347.c1.xyz, vec3(0.550000011920928955078125));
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
        col = mix(col, farc + ((_347.c2.xyz * 0.0500000007450580596923828125) * smoothstep(far - 0.119999997317790985107421875, far, q.y)), vec3(smoothstep(far + AA, far - AA, q.y)));
        col = mix(col, _347.c0.xyz * 0.550000011920928955078125, vec3(smoothstep(near + AA, near - AA, q.y)));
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
            refl = _347.c0.xyz * 0.550000011920928955078125;
        }
        col = (refl * (0.550000011920928955078125 - (0.5 * d))) + (_347.c0.xyz * 0.300000011920928955078125);
        col += (vec3(0.048000000417232513427734375, 0.0540000014007091522216796875, 0.0599999986588954925537109375) * smoothstep(0.0040000001899898052215576171875, 0.0, abs((q.y - hz) + 0.00200000009499490261077880859375)));
    }
    return col;
}

vec2 rot(vec2 p, float a)
{
    float c = cos(a);
    float s = sin(a);
    return vec2((c * p.x) - (s * p.y), (s * p.x) + (c * p.y));
}

vec3 sPlanet(vec2 q, float T)
{
    vec2 param = q;
    float param_1 = 80.0;
    float param_2 = T;
    vec2 param_3 = (q * 2.0) + vec2(3.0);
    float _737 = fbm(param_3);
    vec3 col = (_347.c0.xyz + ((vec3(1.0) * stars(param, param_1, param_2)) * 0.60000002384185791015625)) + ((_347.c1.xyz * 0.1500000059604644775390625) * _737);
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
    vec3 ringc = (mix(_347.c2.xyz, _347.c3.xyz, vec3(smoothstep(R * 1.39999997615814208984375, R * 2.2000000476837158203125, rr))) * gaps) * ringBand;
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
        float _938 = fbm(param_8);
        vec2 param_9 = vec2((n.x * 3.0) + (T * 0.0199999995529651641845703125), lat * 4.0);
        float _954 = fbm(param_9);
        float bands = (_938 * 0.60000002384185791015625) + (0.4000000059604644775390625 * sin((lat * 18.0) + (_954 * 3.0)));
        vec3 surf = mix(_347.c2.xyz, _347.c3.xyz, vec3(0.5 + (0.5 * bands)));
        float dif = clamp(dot(n, lightDir), 0.0, 1.0);
        vec2 param_10 = p;
        float param_11 = 0.319999992847442626953125;
        float sh = 1.0 - ((0.5 * smoothstep(0.02199999988079071044921875, 0.0, abs(rot(param_10, param_11).y + 0.0350000001490116119384765625))) * smoothstep(-0.20000000298023223876953125, 0.20000000298023223876953125, dif));
        vec3 pcol = (surf * (0.039999999105930328369140625 + (1.0499999523162841796875 * pow(dif, 0.800000011920928955078125)))) * sh;
        pcol += (((_347.c3.xyz * 0.25) * pow(1.0 - n.z, 3.0)) * dif);
        col = mix(col, pcol, vec3(smoothstep(R, R - (AA * 1.5), dp)));
    }
    col += ((((_347.c3.xyz * 0.119999997317790985107421875) * exp((-max(dp - R, 0.0)) * 30.0)) * step(R, dp)) * clamp(dot(normalize(vec3(p, 0.0)), lightDir) + 0.300000011920928955078125, 0.0, 1.0));
    if (front && (ringBand > 0.0))
    {
        col = mix(col, ringc, vec3(ringBand * 0.89999997615814208984375));
    }
    return col;
}

vec3 sDeep(vec2 q, float T)
{
    float hx = (_347.size.x / max(_347.size.y, 1.0)) * 0.5;
    vec3 col = mix(_347.c0.xyz, _347.c1.xyz * 0.60000002384185791015625, vec3(smoothstep(-0.5, 0.64999997615814208984375, q.y)));
    vec2 lp = q - vec2(-0.25, 0.949999988079071044921875);
    vec2 ld = lp / vec2(max(length(lp), 0.001000000047497451305389404296875));
    vec2 param = vec2(ld.x * 14.0, T * 0.070000000298023223876953125);
    vec2 param_1 = vec2((ld.x * 37.0) + 4.0, (T * 0.0500000007450580596923828125) + 3.0);
    float sh = _noise(param) * _noise(param_1);
    col += (((mix(_347.c2.xyz, _347.c1.xyz, vec3(0.4000000059604644775390625)) * sh) * 0.550000011920928955078125) * smoothstep(-0.449999988079071044921875, 0.5, q.y));
    vec2 param_2 = q + vec2(T * 0.004999999888241291046142578125, T * 0.010999999940395355224609375);
    float param_3 = 26.0;
    float param_4 = T * 0.5;
    col += ((_347.c3.xyz * 0.300000011920928955078125) * stars(param_2, param_3, param_4));
    vec2 param_5 = (q * 1.7000000476837158203125) + vec2((-T) * 0.0040000001899898052215576171875, T * 0.017999999225139617919921875);
    float param_6 = 30.0;
    float param_7 = T * 0.4000000059604644775390625;
    col += ((_347.c2.xyz * 0.180000007152557373046875) * stars(param_5, param_6, param_7));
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
        bool _1283 = abs(p.x) > 2.2000000476837158203125;
        bool _1290;
        if (!_1283)
        {
            _1290 = p.y > 1.5;
        }
        else
        {
            _1290 = _1283;
        }
        bool _1298;
        if (!_1290)
        {
            _1298 = p.y < (-3.7999999523162841796875);
        }
        else
        {
            _1298 = _1290;
        }
        if (_1298)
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
        vec3 jc = mix(_347.c2.xyz, _347.c3.xyz, vec3(fract(h * 5.30000019073486328125)));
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
    float _1537 = fbm(param);
    vec3 col = _347.c0.xyz + (((_347.c1.xyz * 0.2199999988079071044921875) * _1537) * smoothstep(0.89999997615814208984375, 0.100000001490116119384765625, r));
    vec2 param_1 = q + vec2(2.0);
    float param_2 = 60.0;
    float param_3 = T;
    col += (((vec3(1.0) * stars(param_1, param_2, param_3)) * 0.5) * smoothstep(R * 1.60000002384185791015625, R * 4.0, r));
    vec2 param_4 = ((dir * 2.2000000476837158203125) + vec2(T * 0.0199999995529651641845703125, 0.0)) + vec2(3.0);
    float _1574 = fbm(param_4);
    float s1 = _1574;
    vec2 param_5 = ((dir * 7.0) - vec2(0.0, T * 0.02999999932944774627685546875)) + vec2(s1 * 2.0);
    float _1587 = fbm(param_5);
    float s2 = _1587;
    float fall = R / max(r, R);
    float cor = pow(fall, 2.400000095367431640625 - (1.5 * s1)) * (0.449999988079071044921875 + ((1.0 * s2) * s2));
    col += ((mix(_347.c2.xyz, _347.c3.xyz, vec3(pow(fall, 3.0))) * cor) * 0.949999988079071044921875);
    col += ((_347.c3.xyz * 1.10000002384185791015625) * exp((-max(r - R, 0.0)) * 55.0));
    float ba = 0.89999997615814208984375 + (T * 0.0199999995529651641845703125);
    float bd = length(p - (vec2(cos(ba), sin(ba)) * R));
    col += ((vec3(0.89999997615814208984375) * exp((-bd) * 150.0)) + ((_347.c3.xyz * 0.300000011920928955078125) * exp((-bd) * 16.0)));
    vec2 param_6 = (p * 22.0) + vec2(9.0);
    float _1687 = fbm(param_6);
    vec3 moon = (_347.c0.xyz * 0.3499999940395355224609375) + ((_347.c1.xyz * 0.0500000007450580596923828125) * _1687);
    col = mix(col, moon, vec3(smoothstep(R + AA, R - AA, r)));
    return col;
}

void main()
{
    AA = 0.001000000047497451305389404296875;
    vec2 uv = qt_TexCoord0;
    float asp = _347.size.x / max(_347.size.y, 1.0);
    vec2 q = vec2((uv.x - 0.5) * asp, 0.5 - uv.y);
    AA = 1.0 / max(_347.size.y, 1.0);
    float T = _347.time;
    float e = _347.opt.w;
    int m = int(_347.mode + 0.5);
    vec3 col;
    if (m == 22)
    {
        vec2 param = q;
        float param_1 = T;
        col = sAuroraLake(param, param_1);
    }
    else
    {
        if (m == 25)
        {
            vec2 param_2 = q;
            float param_3 = T;
            col = sPlanet(param_2, param_3);
        }
        else
        {
            if (m == 27)
            {
                vec2 param_4 = q;
                float param_5 = T;
                col = sDeep(param_4, param_5);
            }
            else
            {
                vec2 param_6 = q;
                float param_7 = T;
                col = sEclipse(param_6, param_7);
            }
        }
    }
    col *= (1.0 + (0.100000001490116119384765625 * e));
    vec2 p = vec2(q.x / asp, q.y);
    col *= mix(1.0, 1.0 - (1.2000000476837158203125 * dot(p, p)), _347.opt.y);
    col *= _347.opt.z;
    vec2 param_8 = gl_FragCoord.xy;
    vec2 param_9 = gl_FragCoord.xy + vec2(17.299999237060546875);
    col += vec3(((hash(param_8) + hash(param_9)) - 1.0) / 255.0);
    fragColor = vec4(max(col, vec3(0.0)), 1.0) * _347.qt_Opacity;
}

