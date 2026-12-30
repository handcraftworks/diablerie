struct Lens {
  radius: f32,
  blades: f32,
  roundness: f32,
  aspect: f32,
  rotation: f32,
  gain: f32,
  fringe: f32,
}

override is_fill: bool;

// the fill pass covers the gaps between the rings of the wide one
const WIDE_RINGS = 3;
const FILL_RINGS = 2;
const FILL_SIZE = 1.0 / 6;

@group(0) @binding(2) var<uniform> lens: Lens;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if is_outside(id.xy) {
    return;
  }

  let pixel = vec2f(id.xy) + 0.5;
  let size = select(1 - FILL_SIZE, FILL_SIZE, is_fill);
  let rings = select(WIDE_RINGS, FILL_RINGS, is_fill);
  let color = average(pixel, lens.radius * size, rings);
  textureStore(output, id.xy, power(color, 1 / gain()));
}

// samples rings in the shape of the lens, side by side
fn average(pixel: vec2f, radius: f32, rings: i32) -> vec4f {
  let blades = max(i32(round(lens.blades)), 3);
  let splits = (blades + 5) / blades;
  let stretch = lens_stretch() * radius;

  var color = read_fringed(pixel, vec2f());
  var samples = 1;
  for (var side = 0; side < blades; side++) {
    let start = corner(side, blades);
    let end = corner(side + 1, blades);

    for (var ring = 1; ring <= rings; ring++) {
      let steps = ring * splits;
      for (var i = 0; i < steps; i++) {
        let edge = mix(start, end, f32(i) / f32(steps));
        let point = mix(edge, normalize(edge), saturate(lens.roundness / 100));
        color += read_fringed(pixel, stretch * point * f32(ring) / f32(rings));
      }
      samples += steps;
    }
  }
  return color / f32(samples);
}

fn corner(index: i32, blades: i32) -> vec2f {
  let angle = 2 * PI * f32(index) / f32(blades);
  return vec2f(cos(angle), sin(angle));
}

fn lens_stretch() -> mat2x2f {
  let rotation = radians(lens.rotation);
  let x_axis = vec2f(cos(rotation), sin(rotation));
  return mat2x2f(x_axis * lens.aspect, vec2f(-x_axis.y, x_axis.x));
}

// red spreads a bit further than green, blue a bit less
fn read_fringed(pixel: vec2f, offset: vec2f) -> vec4f {
  let green = power(sample(pixel + offset), gain());
  if is_fill || lens.fringe == 0 {
    return green;
  }

  let fringe = lens.fringe / 100;
  let red = power(sample(pixel + offset * (1 + fringe)), gain());
  let blue = power(sample(pixel + offset * (1 - fringe)), gain());
  return vec4f(red.r, green.g, blue.b, max(green.a, max(red.a, blue.a)));
}

fn sample(place: vec2f) -> vec4f {
  return textureSampleLevel(input, smooth_sampler, place / vec2f(textureDimensions(input)), 0);
}

fn gain() -> f32 {
  return max(lens.gain, 0.01);
}

// makes bright colors count more, without touching the alpha
fn power(color: vec4f, exponent: f32) -> vec4f {
  let straight = max(color.rgb, vec3f()) / max(color.a, 0.0001);
  return vec4f(pow(straight, vec3f(exponent)) * color.a, color.a);
}
