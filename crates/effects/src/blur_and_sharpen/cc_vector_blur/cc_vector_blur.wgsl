struct Vector {
  amount: f32,
  angle_offset: f32,
  revolutions: f32,
  kind: f32,
  property: f32,
}

const CONSTANT_LENGTH = 1;
const PERPENDICULAR = 2;
const DIRECTION_CENTER = 3;
const DIRECTION_FADING = 4;

const RED = 0;
const GREEN = 1;
const BLUE = 2;
const ALPHA = 3;
const LUMINANCE = 4;
const LIGHTNESS = 5;
const HUE = 6;

const SAMPLES = 32;
// how fast the map has to change for the full amount
const STEEPEST = 0.05;

@group(0) @binding(2) var<uniform> vector: Vector;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let size = vec2f(textureDimensions(output));
  let is_fading = vector.kind == DIRECTION_FADING;
  let path = path_at(vec2i(id.xy)) * vector.amount;
  let pixel = vec2f(id.xy) + 0.5;

  var color = vec4f();
  var total = 0.0;
  for (var i = 0; i < SAMPLES; i++) {
    let along = f32(i) / f32(SAMPLES - 1);
    let place = pixel + path * select(along - 0.5, along, is_fading);
    let weight = select(1, 1 - f32(i) / f32(SAMPLES), is_fading);
    color += textureSampleLevel(original, smooth_sampler, place / size, 0) * weight;
    total += weight;
  }
  textureStore(output, id.xy, color / total);
}

fn path_at(pixel: vec2i) -> vec2f {
  let offset = radians(vector.angle_offset);
  if vector.kind >= DIRECTION_CENTER {
    let span = 2 * PI * vector.revolutions;
    return direction(offset + (value_at(pixel) - 0.5) * span);
  }

  let slope = vec2f(
    value_at(pixel + vec2i(1, 0)) - value_at(pixel - vec2i(1, 0)),
    value_at(pixel + vec2i(0, 1)) - value_at(pixel - vec2i(0, 1)),
  ) / 2;
  let steepness = length(slope);
  if steepness < 0.0001 {
    return vec2f();
  }

  let turn = offset + select(0, PI / 2, vector.kind == PERPENDICULAR);
  let along = slope / steepness;
  let path = vec2f(
    along.x * cos(turn) - along.y * sin(turn),
    along.x * sin(turn) + along.y * cos(turn),
  );
  return path * select(saturate(steepness / STEEPEST), 1, vector.kind == CONSTANT_LENGTH);
}

fn direction(angle: f32) -> vec2f {
  return vec2f(sin(angle), -cos(angle));
}

fn value_at(pixel: vec2i) -> f32 {
  let color = read(pixel);
  let brightest = max(color.r, max(color.g, color.b));
  let darkest = min(color.r, min(color.g, color.b));

  switch i32(vector.property) {
    case RED: { return color.r; }
    case GREEN: { return color.g; }
    case BLUE: { return color.b; }
    case ALPHA: { return color.a; }
    case LUMINANCE: { return luminance(color); }
    case LIGHTNESS: { return (brightest + darkest) / 2; }
    case HUE: { return hue(color.rgb, brightest, brightest - darkest); }
    default: { return (brightest - darkest) / max(brightest, 0.0001); }
  }
}

fn hue(color: vec3f, brightest: f32, range: f32) -> f32 {
  if range < 0.0001 {
    return 0;
  }
  if color.r == brightest {
    return fract((color.g - color.b) / range / 6);
  }
  if color.g == brightest {
    return ((color.b - color.r) / range + 2) / 6;
  }
  return ((color.r - color.g) / range + 4) / 6;
}
