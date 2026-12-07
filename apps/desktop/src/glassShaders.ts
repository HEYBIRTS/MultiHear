// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
export const maxSurfaces = 48;

export const vertexSource = `#version 300 es
out vec2 uv;
void main() {
  uv = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(uv * 2.0 - 1.0, 0, 1);
}`;

export const fieldSource = `#version 300 es
precision highp float;
in vec2 uv;
out vec4 color;
uniform float clock;
uniform float dark;
uniform float aspect;

float liquid(vec2 p, vec2 origin, vec2 radius, float period, float phase) {
  float wave = clock * 6.2831853 / period + phase;
  vec2 center = origin + vec2(sin(wave)*.19, cos(wave + phase)*.13);
  vec2 q = (p - center) / (radius * vec2(1.+.17*sin(wave),1.-.12*sin(wave)));
  q.x += .29*sin(q.y*2.2 + wave);
  q.y += .24*sin(q.x*2.5 - wave*.67);
  return 1. / (.28 + dot(q,q)*dot(q,q));
}

void main() {
  vec2 p = vec2(uv.x * aspect, uv.y);
  float a = liquid(p, vec2(.28*aspect,.69), vec2(.27,.24), 67., 1.1);
  float b = liquid(p, vec2(.53*aspect,.48), vec2(.31,.22), 51., 2.7);
  float c = liquid(p, vec2(.79*aspect,.33), vec2(.37,.29), 79., 4.2);
  float surface = a + b + c;
  float shape = smoothstep(.87,1.19,surface);
  float contour = smoothstep(1.04,1.22,surface)*(1.-smoothstep(1.22,1.75,surface));
  float fold = sin(2.3*a - 1.6*b + c + uv.y*8.)*.07 + uv.y*.23;
  color = vec4(shape, contour, shape*fold, 1.);
}`;
export const glassSource = `#version 300 es
precision highp float;
in vec2 uv;
out vec4 color;
uniform sampler2D scene;
uniform vec2 viewport;
uniform vec2 pointer;
uniform float pressed;
uniform float dark;
uniform float optics;
uniform int count;
uniform vec4 boxes[${maxSurfaces}];
uniform vec4 surfaces[${maxSurfaces}];
uniform vec4 clips[${maxSurfaces}];

float roundedBox(vec2 p, vec2 halfsize, float radius) {
  vec2 edge = abs(p) - halfsize + radius;
  return length(max(edge, 0.)) + min(max(edge.x, edge.y), 0.) - radius;
}

float shade(vec4 field) {
  return mix(-.105, .158, dark)*field.x + mix(.043, .060, dark)*field.y
    + field.z*mix(.09, .10, dark);
}
vec3 refractSurface(vec3 under, vec3 base, vec2 p, vec4 box, vec4 material, float edge) {
    vec2 local = p - box.xy;
    vec2 unit = local / box.zw;
    float depth = max(0., -edge);
    float thick = material.y;
    float press = exp(-length((p-pointer)*.046))*pressed;
    float bevel = min(26. + thick*12., min(box.z,box.w)*.74);
    float bevelDepth = clamp(depth / bevel, 0., 1.);
    // Elliptical thickness profile, with a capped slope at the outer edge.
    float radius = 1. - bevelDepth;
    float gradient = radius / sqrt(max(.12,1.-radius*radius));
    vec2 normal = normalize(vec2(
      roundedBox(local + vec2(.8,0.),box.zw,material.x) - roundedBox(local - vec2(.8,0.),box.zw,material.x),
      roundedBox(local + vec2(0.,.8),box.zw,material.x) - roundedBox(local - vec2(0.,.8),box.zw,material.x)
    ) + vec2(.00001));
    float roll = exp(-depth/(4.+thick*5.));
    vec2 shift = (local*(.11 + .045*thick) + normal*gradient*(12.+thick*12.)*(1.+press*.36))
      * optics;
    vec2 origin = uv + vec2(-shift.x, shift.y)/viewport;
    vec4 sampled = texture(scene, origin);
    if (thick < .70) {
      vec2 blur = vec2(5. + optics*4.) / viewport;
      sampled = sampled*.68 + texture(scene, origin+blur)*.16 + texture(scene, origin-blur)*.16;
    }
    vec3 glass = base + vec3(shade(sampled))*(1.05 + thick*.14);
    glass = mix(glass, vec3(mix(.995,.48,dark)), .08+thick*.04);
    float rim = exp(-depth*.66) * (.35+.65*max(0.,dot(normal,vec2(-.55,-.83))));
    float specular = exp(-length((p-pointer)*.015)) * roll * .12;
    float sheen = .022*roll*(.5+.5*sin(unit.x*2. + unit.y*1.3)) + rim*.095 + specular;
    glass += mix(.76,1.,dark) * sheen;
    return mix(under, glass, material.z * (1.-smoothstep(-.6,.9,edge)));
}

void main() {
  vec2 p = vec2(uv.x, 1.-uv.y)*viewport;
  vec4 field = texture(scene, uv);
  vec3 base = mix(vec3(.946), vec3(.041), dark);
  base *= mix(1.025, .975, smoothstep(0.,1.,uv.x*.45 + (1.-uv.y)*.55));
  vec3 result = base + vec3(shade(field))*.82;
  float edge = 0.;
  float belowEdge = 0.;
  int top = -1;
  int below = -1;
  for (int i=0; i<${maxSurfaces}; i++) {
    if (i >= count) break;
    vec4 candidate = boxes[i];
    vec2 center = p - candidate.xy;
    if (any(greaterThan(abs(center), candidate.zw + 1.))) continue;
    vec4 clip = clips[i];
    if (any(lessThan(p, clip.xy)) || any(greaterThanEqual(p, clip.zw))) continue;
    vec4 kind = surfaces[i];
    if (kind.z <= 0.) continue;
    float dist = roundedBox(center, candidate.zw, kind.x);
    if (dist < 1.) {
      if (top >= 0 && surfaces[top].w != kind.w) {
        below = top;
        belowEdge = edge;
      }
      top = i;
      edge = dist;
    }
  }
  if (top >= 0) {
    // A fading surface can overlap a different page or a top-layer popup.
    if (below >= 0 && surfaces[top].z < .999) {
      result = refractSurface(result, base, p, boxes[below], surfaces[below], belowEdge);
    }
    result = refractSurface(result, base, p, boxes[top], surfaces[top], edge);
  }
  color = vec4(result,1.);
}`;

