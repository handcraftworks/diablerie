// cache lines go brrrrr
struct Layer {
  color: vec4f,
  anchor: vec2f,
  position: vec2f,
  scale: vec2f,
  size: vec2f,
  rotation: vec2f,
  opacity: vec2f,
}

struct Range {
  start: u32,
  end: u32,
}

@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var<storage, read> layers: array<Layer>;
@group(0) @binding(3) var<uniform> range: Range;
@group(0) @binding(4) var target_frame: texture_storage_2d<rgba16float, write>;

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
  // base case
  if any(id.xy >= textureDimensions(target_frame)) {
    return;
  }

  let pixel = vec2f(id.xy) + 0.5;
  // painter's algorithm
  var color = over(textureLoad(picture, id.xy, 0), textureLoad(frame, id.xy, 0));
  for (var i = range.start; i < range.end; i++) {
    let layer = layers[i];
    if is_inside(layer, to_layer(layer, pixel)) {
      color = over(layer_color(layer), color);
    }
  }
  textureStore(target_frame, id.xy, color);
}

fn is_inside(layer: Layer, point: vec2f) -> bool {
  return all(point >= vec2f()) && all(point < layer.size);
}

// undoes layer's transform
fn to_layer(layer: Layer, pixel: vec2f) -> vec2f {
  let angle = radians(layer.rotation.x);
  let x_axis = vec2f(cos(angle), sin(angle));
  let y_axis = vec2f(-x_axis.y, x_axis.x);

  let offset = pixel - layer.position;
  let unrotated = vec2f(dot(offset, x_axis), dot(offset, y_axis));
  return unrotated / (layer.scale / 100) + layer.anchor;
}

fn layer_color(layer: Layer) -> vec4f {
  let alpha = layer.color.a * layer.opacity.x / 100;
  return vec4f(layer.color.rgb, 1) * alpha;
}

fn over(above: vec4f, below: vec4f) -> vec4f {
  return above + below * (1 - above.a);
}
