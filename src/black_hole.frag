#version 100
precision highp float;
varying vec2 uv;
uniform vec2 Resolution;
uniform vec3 Eye;
uniform vec3 Forward;
uniform vec3 Right;
uniform vec3 Up;
uniform float Time;
uniform float Exposure;
uniform float Lensing;
uniform float Disk;
uniform float Stars;
const float PI = 3.14159265359;
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
vec3 sky(vec3 direction) {
    vec3 d = normalize(direction);
    vec2 sphere = vec2(atan(d.z, d.x) / (2.0 * PI) + 0.5, acos(clamp(d.y, -1.0, 1.0)) / PI);
    vec2 grid = sphere * vec2(720.0, 360.0);
    vec2 cell = floor(grid);
    vec2 offset = vec2(hash(cell + 4.0), hash(cell + 8.0));
    float point = length(fract(grid) - offset);
    float star = (1.0 - smoothstep(0.015, 0.09, point)) * step(0.984, hash(cell));
    vec3 tint = mix(vec3(0.58, 0.74, 1.0), vec3(1.0, 0.85, 0.65), hash(cell + 2.0));
    return vec3(0.0004, 0.00045, 0.0005) + Stars * star * tint * (0.6 + hash(cell + 9.0));
}
vec3 acceleration(vec3 p, float l2) {
    float r2 = dot(p, p);
    return -1.5 * l2 * p / (r2 * r2 * sqrt(r2)) * Lensing;
}
vec4 emission(vec3 p, vec3 rayVelocity) {
    float r = length(p.xz);
    if (r < 3.0 || r > 12.0 || Disk < 0.5) return vec4(0.0);
    float omega = sqrt(0.5 / (r * r * r));
    float phase = atan(p.z, p.x) - Time * omega;
    float streak = 0.5 + 0.5 * sin(phase * 38.0 + sin(r * 9.0) * 2.0);
    float structure = 0.68 + 0.22 * streak + 0.10 * sin(r * 25.0 + phase * 7.0);
    float flux = pow(3.0 / r, 3.0) * max(0.0, 1.0 - sqrt(3.0 / r));
    float heat = pow(max(flux, 0.0) / 0.0567, 0.25);
    vec3 color = mix(vec3(0.65, 0.09, 0.018), vec3(1.0, 0.58, 0.19), heat);
    color = mix(color, vec3(0.78, 0.88, 1.0), pow(heat, 6.0) * 0.6);
    vec3 tangent = normalize(vec3(-p.z, 0.0, p.x));
    float beta = sqrt(0.5 / (r - 1.0));
    float towardObserver = dot(tangent, -normalize(rayVelocity));
    float shift = sqrt(1.0 - 1.0 / r) * sqrt(1.0 - beta * beta) / (1.0 - beta * towardObserver);
    float edge = smoothstep(3.0, 3.25, r) * (1.0 - smoothstep(10.0, 12.0, r));
    return vec4(color * heat * structure * pow(shift, 3.0) * 3.5, edge * 0.88);
}
void main() {
    vec2 screen = (uv * 2.0 - 1.0) * vec2(Resolution.x / Resolution.y, -1.0);
    float focalScale = 0.52 * max(1.0, Resolution.y / Resolution.x);
    vec3 direction = normalize(Forward + focalScale * (screen.x * Right + screen.y * Up));
    vec3 p = Eye;
    // Static observer's local direction -> affine coordinate velocity (E = 1).
    vec3 radial = normalize(Eye);
    float radialPart = dot(direction, radial);
    float lapse = sqrt(1.0 - 1.0 / length(Eye));
    vec3 v = radialPart * radial + (direction - radialPart * radial) / lapse;
    if (Lensing < 0.5) v = direction;
    vec3 angularMomentum = cross(p, v);
    float l2 = dot(angularMomentum, angularMomentum);
    vec3 light = vec3(0.0);
    float transmission = 1.0;
    bool escaped = false;
    for (int i = 0; i < 360; i++) {
        float r = length(p);
        if (r < 1.0 || transmission < 0.02) break;
        if (r > 65.0) { escaped = true; break; }
        float h = clamp(r * 0.055, 0.025, 2.0);
        vec3 midP = p + 0.5 * h * v;
        vec3 midV = v + 0.5 * h * acceleration(p, l2);
        vec3 nextP = p + h * midV;
        vec3 nextV = v + h * acceleration(midP, l2);
        if (p.y * nextP.y < 0.0) {
            float t = p.y / (p.y - nextP.y);
            vec4 sampleColor = emission(mix(p, nextP, t), mix(v, nextV, t));
            light += transmission * sampleColor.rgb * sampleColor.a;
            transmission *= 1.0 - sampleColor.a;
        }
        p = nextP;
        v = nextV;
    }
    if (escaped) light += transmission * sky(v);
    vec3 mapped = vec3(1.0) - exp(-light * Exposure);
    gl_FragColor = vec4(pow(mapped, vec3(1.0 / 2.2)), 1.0);
}
