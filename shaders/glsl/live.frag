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

uniform buf _184;

in vec2 qt_TexCoord0;
out vec4 fragColor;

float hash(vec2 p)
{
    vec3 q = fract(p.xyx * 0.103100001811981201171875);
    q += vec3(dot(q, q.yzx + vec3(33.3300018310546875)));
    return fract((q.x + q.y) * q.z);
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

vec3 silk(vec2 p, float t)
{
    vec3 col = _184.c0.xyz;
    vec2 param = (p * 0.800000011920928955078125) + vec2(t * 0.60000002384185791015625, (-t) * 0.4000000059604644775390625);
    float _203 = fbm(param);
    float n = _203;
    vec3 _270;
    vec3 _280;
    for (int k = 0; k < 3; k++)
    {
        float o = float(k);
        float y = ((p.y + (0.25 * sin(((p.x * (1.39999997615814208984375 + (0.300000011920928955078125 * o))) + (t * (1.2000000476837158203125 - (0.25 * o)))) + (o * 2.099999904632568359375)))) + (0.3499999940395355224609375 * (n - 0.5))) - (0.180000007152557373046875 * (o - 1.0));
        float fold = exp(((-y) * y) * (18.0 + (10.0 * o)));
        float sheen = pow(fold, 6.0);
        if (k == 0)
        {
            _270 = _184.c1.xyz;
        }
        else
        {
            if (k == 1)
            {
                _280 = _184.c2.xyz;
            }
            else
            {
                _280 = _184.c3.xyz;
            }
            _270 = _280;
        }
        vec3 lc = _270;
        col += (lc * ((fold * 0.75) + (sheen * 0.5)));
    }
    return col;
}

vec3 horizon(vec2 uv, vec2 p, float asp, float t)
{
    float hy = 0.63999998569488525390625;
    vec2 sp = vec2((_184.sun.x - 0.5) * asp, _184.sun.y - 0.5);
    float moon = float(_184.sun.w < 0.0);
    float sw = abs(_184.sun.w);
    vec3 col;
    if (uv.y < hy)
    {
        float k = pow(uv.y / hy, 1.60000002384185791015625);
        col = mix(_184.c1.xyz, _184.c3.xyz, vec3(k)) * 1.25;
        vec2 param = vec2((p.x * 1.5) + (t * 0.4000000059604644775390625), (p.y * 5.0) - (t * 0.100000001490116119384765625));
        float _375 = fbm(param);
        float cl = _375;
        col = mix(col, mix(_184.c2.xyz, _184.c3.xyz, vec3(k)), vec3((smoothstep(0.5, 0.85000002384185791015625, cl) * 0.3499999940395355224609375) * (0.4000000059604644775390625 + k)));
        float d = length(p - sp);
        col += ((mix(_184.c3.xyz, vec3(1.0, 0.949999988079071044921875, 0.85000002384185791015625), vec3(0.4000000059604644775390625)) * sw) * ((0.3499999940395355224609375 * exp(((-d) * d) * 6.0)) + (0.60000002384185791015625 * exp(((-d) * d) * 60.0))));
        col += ((mix(vec3(1.0, 0.930000007152557373046875, 0.800000011920928955078125), vec3(0.85000002384185791015625, 0.89999997615814208984375, 1.0), vec3(moon)) * sw) * smoothstep(_184.sun.z, _184.sun.z * 0.800000011920928955078125, d));
    }
    else
    {
        float depth = (uv.y - hy) / (1.0 - hy);
        col = mix(mix(_184.c3.xyz, _184.c2.xyz, vec3(0.5)), _184.c0.xyz * 1.2999999523162841796875, vec3(pow(depth, 0.699999988079071044921875)));
        float z = 1.0 / (depth + 0.039999999105930328369140625);
        vec2 wp = vec2((p.x * z) * 0.60000002384185791015625, (z * 1.2000000476837158203125) - (t * 6.0));
        vec2 param_1 = (wp * vec2(1.0, 0.60000002384185791015625)) + vec2(t * 0.800000011920928955078125, 0.0);
        float _500 = fbm(param_1);
        float w = _500;
        float crest = smoothstep(0.550000011920928955078125, 0.800000011920928955078125, w);
        col += (((_184.c2.xyz * crest) * 0.25) * (1.0 - (depth * 0.60000002384185791015625)));
        float road = exp(-pow((p.x - sp.x) * (2.0 + (depth * 6.0)), 2.0));
        vec2 param_2 = vec2((p.x * 90.0) * (0.300000011920928955078125 + depth), (z * 6.0) - (t * 14.0));
        float gl = smoothstep(0.62000000476837158203125, 0.89999997615814208984375, _noise(param_2));
        col += (((((mix(_184.c3.xyz, vec3(1.0), vec3(0.5)) * sw) * road) * (0.25 + (gl * 0.89999997615814208984375))) * (1.0 - (depth * 0.5))) * step(sp.y, (hy - 0.5) + 0.0199999995529651641845703125));
    }
    col += ((_184.c3.xyz * 0.4000000059604644775390625) * exp(-pow((uv.y - hy) * 22.0, 2.0)));
    return col;
}

vec3 topo(vec2 p, float t)
{
    vec2 q = (p * 1.2999999523162841796875) + vec2(t * 0.25, (-t) * 0.1500000059604644775390625);
    vec2 param = (q * 0.699999988079071044921875) + vec2(t * 0.20000000298023223876953125);
    float _617 = fbm(param);
    vec2 param_1 = ((q * 0.699999988079071044921875) - vec2(t * 0.20000000298023223876953125)) + vec2(3.0);
    float _627 = fbm(param_1);
    vec2 param_2 = q + (vec2(_617, _627) * 0.3499999940395355224609375);
    float _632 = fbm(param_2);
    float f = _632;
    vec3 col = mix(_184.c0.xyz, _184.c1.xyz, vec3(smoothstep(0.20000000298023223876953125, 0.800000011920928955078125, f) * 0.800000011920928955078125));
    float v = f * 16.0;
    float w = fwidth(v);
    float line = 1.0 - smoothstep(0.5 * w, 1.5 * w, abs(fract(v + 0.5) - 0.5));
    float major = 1.0 - smoothstep(0.5 * w, 1.7999999523162841796875 * w, abs(fract((v / 4.0) + 0.5) - 0.5) * 4.0);
    col += (mix(_184.c2.xyz, _184.c3.xyz, vec3(smoothstep(0.300000011920928955078125, 0.800000011920928955078125, f))) * ((line * 0.20000000298023223876953125) + (major * 0.319999992847442626953125)));
    return col;
}

vec3 dunes(vec2 p, float t, out float sm)
{
    float k = clamp(p.y + 0.5, 0.0, 1.0);
    vec3 col = mix(_184.c1.xyz, _184.c3.xyz, vec3(smoothstep(0.0, 0.60000002384185791015625, k)));
    vec2 sp2 = vec2(0.3499999940395355224609375, -0.0199999995529651641845703125);
    col += ((_184.c3.xyz * 0.4000000059604644775390625) * exp((-dot(p - sp2, p - sp2)) * 8.0));
    sm = 1.0 - smoothstep(-0.25, 0.0, p.y);
    for (int i = 0; i < 4; i++)
    {
        float L = float(i);
        float x = ((p.x * (1.2000000476837158203125 + (L * 0.5))) + (L * 3.7000000476837158203125)) + (t * (0.0500000007450580596923828125 + (0.07999999821186065673828125 * L)));
        vec2 param = vec2(x * 2.0, L);
        float _797 = fbm(param);
        float y0 = (((((-0.0199999995529651641845703125) + (L * 0.100000001490116119384765625)) + (0.0599999986588954925537109375 * sin(x * 1.2999999523162841796875))) + (0.039999999105930328369140625 * sin((x * 2.7000000476837158203125) + 1.0))) + (0.0199999995529651641845703125 * _797)) - (0.0500000007450580596923828125 * abs(sin((x * 1.10000002384185791015625) + 0.5)));
        if (p.y > y0)
        {
            float slope = (0.078000001609325408935546875 * cos(x * 1.2999999523162841796875)) + (0.108000002801418304443359375 * cos((x * 2.7000000476837158203125) + 1.0));
            float lit = clamp(0.5 + (slope * 4.0), 0.0, 1.0);
            vec3 sand = mix(_184.c2.xyz, _184.c3.xyz, vec3(lit * 0.60000002384185791015625)) * (1.0 - (0.1500000059604644775390625 * L));
            vec2 param_1 = p * 8.0;
            float rip = 0.5 + (0.5 * sin((((p.x * 60.0) + ((p.y - y0) * 120.0)) + (_noise(param_1) * 6.0)) * (1.0 + (L * 0.300000011920928955078125))));
            sand *= (0.920000016689300537109375 + (0.07999999821186065673828125 * rip));
            vec2 param_2 = vec2((p.x * 10.0) - (t * 12.0), L);
            float haze = exp((-(p.y - y0)) * 40.0) * _noise(param_2);
            col = mix(_184.c0.xyz, sand, vec3(0.85000002384185791015625 - (0.1500000059604644775390625 * L))) + ((_184.c3.xyz * haze) * 0.1500000059604644775390625);
        }
    }
    return col;
}

float ridged(float x, float L)
{
    float r = 0.0;
    float a = 0.5;
    float f = 1.0;
    for (int i = 0; i < 4; i++)
    {
        vec2 param = vec2(x * f, L * 7.0);
        r += (a * (1.0 - abs((_noise(param) * 2.0) - 1.0)));
        f *= 2.099999904632568359375;
        a *= 0.5;
    }
    return r;
}

vec3 mountains(vec2 uv, vec2 p, float asp, float t, out float sm)
{
    float k = clamp(uv.y / 0.699999988079071044921875, 0.0, 1.0);
    vec3 col = mix(_184.c1.xyz, _184.c3.xyz, vec3(pow(k, 1.5))) * 1.14999997615814208984375;
    vec2 sp = vec2((_184.sun.x - 0.5) * asp, _184.sun.y - 0.5);
    float sw = abs(_184.sun.w);
    float moon = float(_184.sun.w < 0.0);
    float d = length(p - sp);
    col += ((mix(_184.c3.xyz, vec3(1.0, 0.949999988079071044921875, 0.85000002384185791015625), vec3(0.4000000059604644775390625)) * sw) * ((0.300000011920928955078125 * exp(((-d) * d) * 6.0)) + (0.5 * exp(((-d) * d) * 60.0))));
    col += ((mix(vec3(1.0, 0.930000007152557373046875, 0.800000011920928955078125), vec3(0.85000002384185791015625, 0.89999997615814208984375, 1.0), vec3(moon)) * sw) * smoothstep(_184.sun.z, _184.sun.z * 0.800000011920928955078125, d));
    sm = 1.0 - k;
    for (int i = 0; i < 5; i++)
    {
        float L = float(i);
        float x = ((p.x * (1.0 + (L * 0.60000002384185791015625))) + (L * 5.30000019073486328125)) + ((t * 0.039999999105930328369140625) * (L + 1.0));
        float param = x;
        float param_1 = L;
        float y0 = (0.0199999995529651641845703125 + (L * 0.07500000298023223876953125)) - ((0.2800000011920928955078125 * ridged(param, param_1)) * (1.0 - (L * 0.119999997317790985107421875)));
        if (p.y > y0)
        {
            vec3 lc = mix(mix(_184.c3.xyz, _184.c1.xyz, vec3(0.5)) * 0.85000002384185791015625, _184.c0.xyz, vec3(L / 4.0));
            vec2 param_2 = vec2((p.x * 2.0) - (t * (0.5 + (0.20000000298023223876953125 * L))), (p.y * 4.0) + L);
            float _1132 = fbm(param_2);
            float fogA = (smoothstep(y0, y0 + 0.180000007152557373046875, p.y) * _1132) * (0.550000011920928955078125 - (0.07999999821186065673828125 * L));
            col = mix(lc, mix(_184.c3.xyz, _184.c1.xyz, vec3(0.4000000059604644775390625)) * 0.89999997615814208984375, vec3(fogA));
            sm = 0.0;
        }
    }
    return col;
}

void main()
{
    vec2 uv = qt_TexCoord0;
    float asp = _184.size.x / max(_184.size.y, 1.0);
    vec2 p = vec2((uv.x - 0.5) * asp, uv.y - 0.5);
    float t = _184.time * 0.04500000178813934326171875;
    float e = _184.opt.w;
    int m = int(_184.mode + 0.5);
    float sm = 1.0;
    vec3 col;
    if (m == 3)
    {
        vec2 param = p;
        float param_1 = t;
        col = silk(param, param_1);
    }
    else
    {
        if (m == 5)
        {
            vec2 param_2 = uv;
            vec2 param_3 = p;
            float param_4 = asp;
            float param_5 = t;
            col = horizon(param_2, param_3, param_4, param_5);
            sm = max(0.0, 1.0 - (uv.y / 0.63999998569488525390625));
        }
        else
        {
            if (m == 9)
            {
                vec2 param_6 = p;
                float param_7 = t;
                col = topo(param_6, param_7);
            }
            else
            {
                if (m == 12)
                {
                    vec2 param_8 = p;
                    float param_9 = t;
                    float param_10 = sm;
                    vec3 _1244 = dunes(param_8, param_9, param_10);
                    sm = param_10;
                    col = _1244;
                }
                else
                {
                    vec2 param_11 = uv;
                    vec2 param_12 = p;
                    float param_13 = asp;
                    float param_14 = t;
                    float param_15 = sm;
                    vec3 _1257 = mountains(param_11, param_12, param_13, param_14, param_15);
                    sm = param_15;
                    col = _1257;
                }
            }
        }
    }
    if ((_184.opt.x > 0.0) && (sm > 0.0))
    {
        vec2 g = (uv * _184.size) / vec2(3.0);
        vec2 id = floor(g);
        vec2 f = fract(g) - vec2(0.5);
        vec2 param_16 = id;
        float h = hash(param_16);
        float s = step(0.98500001430511474609375, h) * smoothstep(0.3499999940395355224609375, 0.0, length(f));
        s *= (0.550000011920928955078125 + (0.449999988079071044921875 * sin((_184.time * (0.60000002384185791015625 + (2.0 * fract(h * 37.0)))) + (h * 60.0))));
        col += (((vec3(0.85000002384185791015625, 0.89999997615814208984375, 1.0) * s) * _184.opt.x) * sm);
    }
    col *= (1.0 + (0.119999997317790985107421875 * e));
    col += (((_184.c3.xyz * e) * 0.039999999105930328369140625) * exp((-dot(p, p)) * 2.5));
    col *= mix(1.0, 1.0 - ((0.550000011920928955078125 * dot(p / vec2(asp, 1.0), p / vec2(asp, 1.0))) * 2.2000000476837158203125), _184.opt.y);
    col *= _184.opt.z;
    vec2 param_17 = gl_FragCoord.xy;
    vec2 param_18 = gl_FragCoord.xy + vec2(17.299999237060546875);
    col += vec3(((hash(param_17) + hash(param_18)) - 1.0) / 255.0);
    fragColor = vec4(col, 1.0) * _184.qt_Opacity;
}

