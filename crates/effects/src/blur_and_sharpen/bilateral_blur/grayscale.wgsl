@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let color = textureLoad(input, id.xy, 0);
  textureStore(output, id.xy, vec4f(vec3f(luminance(color)), color.a));
}
