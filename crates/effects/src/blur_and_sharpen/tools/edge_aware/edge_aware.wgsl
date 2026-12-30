struct EdgeAware {
  step: f32,
  threshold: f32,
}

@group(0) @binding(2) var<uniform> edge_aware: EdgeAware;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let pixel = vec2i(id.xy);
  let step = i32(round(edge_aware.step));
  let center = read(pixel);
  var color = vec4f();
  var total = 0.0;

  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let sample = read(pixel + vec2i(x, y) * step);
      let weight = f32((2 - abs(x)) * (2 - abs(y))) * similarity(sample, center);
      color += sample * weight;
      total += weight;
    }
  }
  textureStore(output, pixel, color / total);
}

// 1 for the same color, almost 0 past the threshold
fn similarity(a: vec4f, b: vec4f) -> f32 {
  let difference = (a - b) / max(edge_aware.threshold, 0.001);
  return exp(-2 * dot(difference, difference));
}
