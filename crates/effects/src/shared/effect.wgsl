// every effect shader starts with this file
@group(0) @binding(0) var input: texture_2d<f32>;
@group(0) @binding(1) var output: texture_storage_2d<rgba16float, write>;
// binding 2 is for the params of the effect
@group(0) @binding(3) var smooth_sampler: sampler;
@group(0) @binding(4) var original: texture_2d<f32>;

const PI = 3.14159265;

fn is_outside(pixel: vec2u) -> bool {
  return any(pixel >= textureDimensions(output));
}

// repeats the edges
fn read(pixel: vec2i) -> vec4f {
  let last = vec2i(textureDimensions(input)) - 1;
  return textureLoad(input, clamp(pixel, vec2i(), last), 0);
}

// transparent past the edges
fn read_inside(pixel: vec2i) -> vec4f {
  let is_outside = any(pixel < vec2i()) || any(pixel >= vec2i(textureDimensions(input)));
  return select(read(pixel), vec4f(), is_outside);
}

fn luminance(color: vec4f) -> f32 {
  return dot(color.rgb, vec3f(0.2126, 0.7152, 0.0722));
}

// smoothly mixes the random values around `place`
fn noise(place: vec3f) -> vec2f {
  let cell = vec3i(floor(place));
  let blend = smoothstep(vec3f(), vec3f(1), fract(place));
  return mix(noise_slice(cell, blend.xy), noise_slice(cell + vec3i(0, 0, 1), blend.xy), blend.z);
}

fn noise_slice(cell: vec3i, blend: vec2f) -> vec2f {
  let top = mix(random(cell), random(cell + vec3i(1, 0, 0)), blend.x);
  let bottom = mix(random(cell + vec3i(0, 1, 0)), random(cell + vec3i(1, 1, 0)), blend.x);
  return mix(top, bottom, blend.y);
}

// pcg3d, from -1 to 1
fn random(cell: vec3i) -> vec2f {
  var v = vec3u(cell) * 1664525 + 1013904223;
  v += v.yzx * v.zxy;
  v ^= v >> vec3u(16);
  v += v.yzx * v.zxy;
  return vec2f(v.xy) / 2147483648 - 1;
}
