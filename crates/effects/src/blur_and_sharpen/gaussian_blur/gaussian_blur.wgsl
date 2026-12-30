struct Gaussian {
  radius: f32,
  repeat_edges: f32,
}

override is_vertical: bool;

const STRIP = 256;
const MAX_RADIUS = 64;

@group(0) @binding(2) var<uniform> blur: Gaussian;

var<workgroup> strip: array<vec4f, STRIP + 2 * MAX_RADIUS>;

@compute @workgroup_size(STRIP)
fn main(
  @builtin(workgroup_id) group: vec3u,
  @builtin(local_invocation_id) local: vec3u,
) {
  let reach = clamp(i32(ceil(blur.radius)), 0, MAX_RADIUS);
  let start = i32(group.x) * STRIP;
  let across = i32(group.y);
  let index = i32(local.x);

  for (var i = index; i < STRIP + 2 * reach; i += STRIP) {
    let pixel = pixel_at(start + i - reach, across);
    strip[i] = select(read_inside(pixel), read(pixel), blur.repeat_edges != 0);
  }
  workgroupBarrier();

  let pixel = pixel_at(start + index, across);
  if all(pixel < vec2i(textureDimensions(input))) {
    textureStore(output, pixel, gaussian(index + reach, reach));
  }
}

fn pixel_at(along: i32, across: i32) -> vec2i {
  return select(vec2i(along, across), vec2i(across, along), is_vertical);
}

fn gaussian(center: i32, reach: i32) -> vec4f {
  let sigma = clamp(blur.radius, 0.001, f32(MAX_RADIUS)) / 3;
  var color = strip[center];
  var total = 1.0;
  for (var i = 1; i <= reach; i++) {
    let weight = exp(-0.5 * f32(i * i) / (sigma * sigma));
    color += (strip[center - i] + strip[center + i]) * weight;
    total += 2 * weight;
  }
  return color / total;
}
