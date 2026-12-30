@group(0) @binding(2) var<uniform> amount: f32;

// pushes every pixel away from the average of its neighbors
@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let pixel = vec2i(id.xy);
  let color = read(pixel);
  let sideways = read(pixel - vec2i(1, 0)) + read(pixel + vec2i(1, 0));
  let upright = read(pixel - vec2i(0, 1)) + read(pixel + vec2i(0, 1));
  let sharp = color + (color - (sideways + upright) / 4) * amount / 100;
  textureStore(output, pixel, vec4f(clamp(sharp.rgb, vec3f(), color.aaa), color.a));
}
