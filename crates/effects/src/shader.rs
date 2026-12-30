use crate::Picture;
use diablerie_gpu::{Gpu, tiles};
use std::{collections::HashMap, ptr::from_ref};
use wgpu::{BindingResource, BindingType, TextureViewDimension};
use zerocopy::IntoBytes;

type Constants = &'static [(&'static str, f64)];

/// one shader of an effect, compiled the first time it runs
pub struct Shader {
  source: &'static str,
  constants: Constants,
}

/// compiled shaders, by the address of their `Shader`
#[derive(Default)]
pub struct Pipelines(HashMap<usize, wgpu::ComputePipeline>);

impl Shader {
  pub const fn new(source: &'static str) -> Self {
    Self::with(source, &[])
  }

  pub const fn with(source: &'static str, constants: Constants) -> Self {
    Self { source, constants }
  }

  /// for shaders with a workgroup size of 8x8
  pub fn run<const N: usize>(&'static self, picture: &mut Picture, params: [f32; N]) {
    self.run_groups(picture, params, tiles(picture.size));
  }

  /// `params` are in the same order as in the shader
  pub fn run_groups<const N: usize>(
    &'static self,
    Picture { gpu, pipelines, encoder, textures, original, .. }: &mut Picture,
    params: [f32; N],
    groups: [u32; 2],
  ) {
    let address = from_ref(self).addr();
    let pipeline = pipelines.0.entry(address).or_insert_with(|| self.compile(gpu));
    let params = gpu.uniform(params.as_bytes());

    let resources = [
      BindingResource::TextureView(textures.front),
      BindingResource::TextureView(textures.back),
      params.as_entire_binding(),
      BindingResource::Sampler(&gpu.sampler),
      BindingResource::TextureView(original),
    ];
    gpu.run(encoder, pipeline, resources, groups);
    textures.flip();
  }

  /// the bindings are the ones in effect.wgsl
  fn compile(&self, gpu: &Gpu) -> wgpu::ComputePipeline {
    let texture = BindingType::Texture {
      sample_type: wgpu::TextureSampleType::Float { filterable: true },
      view_dimension: TextureViewDimension::D2,
      multisampled: false,
    };
    let output = BindingType::StorageTexture {
      access: wgpu::StorageTextureAccess::WriteOnly,
      format: wgpu::TextureFormat::Rgba16Float,
      view_dimension: TextureViewDimension::D2,
    };
    let params = BindingType::Buffer {
      ty: wgpu::BufferBindingType::Uniform,
      has_dynamic_offset: false,
      min_binding_size: None,
    };
    let sampler = BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
    let layout = gpu.layout([texture, output, params, sampler, texture]);

    let source = [include_str!("shared/effect.wgsl"), self.source].concat();
    gpu.pipeline(&source, self.constants, Some(&layout))
  }
}
