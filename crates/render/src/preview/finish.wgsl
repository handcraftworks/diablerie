@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> canvas: array<u32>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let size = textureDimensions(frame);
  if any(id.xy >= size) {
    return;
  }

  let color = to_straight(textureLoad(frame, id.xy, 0));
  canvas[id.y * size.x + id.x] = pack4x8unorm(color.bgra);
}

// alpha blend trick
fn to_straight(color: vec4f) -> vec4f {
  return vec4f(color.rgb / max(color.a, 0.0001), color.a);
}
