struct Sweep {
  center: vec2f,
  shift: vec2f,
  angle: f32,
  zoom: f32,
  middle: f32,
  fade: f32,
  scratch: f32,
  pick: f32,
}

const SAMPLES = 8;
const BRIGHTEST = 1;
const DARKEST = 2;

@group(0) @binding(2) var<uniform> sweep: Sweep;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let size = vec2f(textureDimensions(output));
  let pixel = vec2f(id.xy) + 0.5;
  let turn = sweep.angle * turn_of_ring(distance(pixel, sweep.center));
  var sum = vec4f();
  var total = 0.0;
  var brightest = vec4f();
  var darkest = vec4f(1);

  for (var i = 0; i < SAMPLES; i++) {
    let place = move_along(pixel, turn, f32(i) - sweep.middle);
    let color = textureSampleLevel(input, smooth_sampler, place / size, 0);
    let weight = exp(-sweep.fade * f32(i));
    sum += color * weight;
    total += weight;
    brightest = max(brightest, color);
    darkest = min(darkest, color);
  }

  var result = sum / total;
  if sweep.pick == BRIGHTEST {
    result = brightest;
  } else if sweep.pick == DARKEST {
    result = darkest;
  }
  textureStore(output, id.xy, result);
}

fn move_along(pixel: vec2f, turn: f32, steps: f32) -> vec2f {
  let angle = turn * steps;
  let x_axis = vec2f(cos(angle), sin(angle));
  let y_axis = vec2f(-x_axis.y, x_axis.x);

  let offset = (pixel - sweep.center) * exp(sweep.zoom * steps);
  return sweep.center + x_axis * offset.x + y_axis * offset.y + sweep.shift * steps;
}

fn turn_of_ring(radius: f32) -> f32 {
  let scratch = abs(random(vec3i(i32(radius), 0, 0)).x);
  return select(1, scratch, sweep.scratch != 0);
}
