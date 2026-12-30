const ADD = 1;
const SCREEN = 2;
const MULTIPLY = 3;
const LIGHTEN = 4;
const DARKEN = 5;

@group(0) @binding(2) var<uniform> mode: f32;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let sideways = textureLoad(original, id.xy, 0);
  let upright = textureLoad(input, id.xy, 0);
  textureStore(output, id.xy, blend(sideways, upright));
}

fn blend(a: vec4f, b: vec4f) -> vec4f {
  switch i32(mode) {
    case ADD: { return min(a + b, vec4f(1)); }
    case SCREEN: { return a + b - a * b; }
    case MULTIPLY: { return a * b; }
    case LIGHTEN: { return max(a, b); }
    case DARKEN: { return min(a, b); }
    default: { return (a + b) / 2; }
  }
}
