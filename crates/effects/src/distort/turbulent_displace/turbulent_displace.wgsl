struct Displace {
  amount: f32,
  size: f32,
  evolution: f32,
}

@group(0) @binding(2) var<uniform> displace: Displace;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let pixel = vec2f(id.xy);
  let place = vec3f(pixel / max(displace.size, 1), displace.evolution / 360);
  let offset = noise(place) * displace.amount;
  textureStore(output, id.xy, sample(pixel + offset));
}

// mixes the 4 closest pixels
fn sample(place: vec2f) -> vec4f {
  let corner = vec2i(floor(place));
  let blend = fract(place);
  let top = mix(read_inside(corner), read_inside(corner + vec2i(1, 0)), blend.x);
  let bottom = mix(read_inside(corner + vec2i(0, 1)), read_inside(corner + 1), blend.x);
  return mix(top, bottom, blend.y);
}
