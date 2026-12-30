struct Fractal {
  size: f32,
  complexity: f32,
  contrast: f32,
  evolution: f32,
}

@group(0) @binding(2) var<uniform> fractal: Fractal;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let alpha = textureLoad(input, id.xy, 0).a;
  if alpha == 0 {
    textureStore(output, id.xy, vec4f());
    return;
  }

  let place = vec3f(vec2f(id.xy) / max(fractal.size, 1), fractal.evolution / 360);
  let brightness = saturate(0.5 + layered_noise(place) * fractal.contrast / 100);
  textureStore(output, id.xy, vec4f(vec3f(brightness), 1) * alpha);
}

// every layer is twice as detailed and half as strong
fn layered_noise(start: vec3f) -> f32 {
  let complexity = clamp(fractal.complexity, 1, 20);
  var place = start;
  var strength = 1.0;
  var value = 0.0;
  var total = 0.0;

  for (var i = 0.0; i < complexity; i += 1) {
    let weight = strength * min(complexity - i, 1);
    value += noise(place).x * weight;
    total += weight;
    place = place * 2 + 5.3;
    strength /= 2;
  }
  return value / total;
}
