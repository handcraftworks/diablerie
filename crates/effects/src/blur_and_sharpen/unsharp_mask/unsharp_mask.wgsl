struct Mask {
  amount: f32,
  threshold: f32,
}

@group(0) @binding(2) var<uniform> mask: Mask;

// adds back what the blur took away
@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let color = textureLoad(original, id.xy, 0);
  let detail = color.rgb - textureLoad(input, id.xy, 0).rgb;
  let is_strong = abs(detail) >= vec3f(mask.threshold / 255);
  let sharp = color.rgb + select(vec3f(), detail, is_strong) * mask.amount / 100;
  textureStore(output, id.xy, vec4f(clamp(sharp, vec3f(), color.aaa), color.a));
}
