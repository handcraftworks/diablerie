struct Edges {
  threshold: f32,
  overlay: f32,
}

@group(0) @binding(2) var<uniform> edges: Edges;

// white where a color changes by more than the threshold
@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let pixel = vec2i(id.xy);
  let color = read(pixel);
  let right = read(pixel + vec2i(1, 0));
  let below = read(pixel + vec2i(0, 1));
  let change = max(distance(color, right), distance(color, below));

  let base = vec4f(color.rgb * edges.overlay, color.a);
  textureStore(output, pixel, select(base, color.aaaa, change > edges.threshold));
}
