struct BoxBlur {
  red: f32,
  green: f32,
  blue: f32,
  alpha: f32,
  repeat_edges: f32,
}

override is_vertical: bool;

@group(0) @binding(2) var<uniform> blur: BoxBlur;

// walks along a whole line, keeping the sum of the pixels in the box
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let size = vec2i(textureDimensions(input));
  let length = select(size.x, size.y, is_vertical);
  let lines = select(size.y, size.x, is_vertical);
  let line = i32(id.x);
  if line >= lines {
    return;
  }

  let radius = clamp(vec4f(blur.red, blur.green, blur.blue, blur.alpha), vec4f(), vec4f(f32(length)));
  let reach = vec4i(radius);
  let farthest = max(max(reach.r, reach.g), max(reach.b, reach.a));

  var sum = vec4f();
  for (var i = -farthest; i <= farthest; i++) {
    sum += select(vec4f(), read_line(line, i), vec4i(abs(i)) <= reach);
  }

  for (var i = 0; i < length; i++) {
    let next = read_channels(line, i + reach + 1);
    let ends = next + read_channels(line, i - reach - 1);
    let color = (sum + ends * fract(radius)) / (2 * radius + 1);
    textureStore(output, pixel_at(line, i), color);
    sum += next - read_channels(line, i - reach);
  }
}

fn read_channels(line: i32, along: vec4i) -> vec4f {
  let first = read_line(line, along.r);
  if all(along == along.rrrr) {
    return first;
  }
  return vec4f(first.r, read_line(line, along.g).g, read_line(line, along.b).b, read_line(line, along.a).a);
}

fn read_line(line: i32, along: i32) -> vec4f {
  let pixel = pixel_at(line, along);
  return select(read_inside(pixel), read(pixel), blur.repeat_edges != 0);
}

fn pixel_at(line: i32, along: i32) -> vec2i {
  return select(vec2i(along, line), vec2i(line, along), is_vertical);
}
