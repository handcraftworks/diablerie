use anyhow::Result;
use wgpu::{
  BufferUsages, TextureUsages,
  util::{BufferInitDescriptor, DeviceExt},
};

pub struct Gpu {
  pub device: wgpu::Device,
  pub queue: wgpu::Queue,
  pub sampler: wgpu::Sampler,
}

impl Gpu {
  pub async fn connect() -> Result<Self> {
    let instance = wgpu::Instance::default();
    let fastest = wgpu::RequestAdapterOptions {
      power_preference: wgpu::PowerPreference::HighPerformance,
      ..Default::default()
    };
    let adapter = instance.request_adapter(&fastest).await?;
    let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor::default()).await?;
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
      mag_filter: wgpu::FilterMode::Linear,
      min_filter: wgpu::FilterMode::Linear,
      ..Default::default()
    });
    Ok(Self { device, queue, sampler })
  }

  #[must_use]
  pub fn layout<const N: usize>(&self, bindings: [wgpu::BindingType; N]) -> wgpu::PipelineLayout {
    let entries = numbered(bindings, |binding, ty| wgpu::BindGroupLayoutEntry {
      binding,
      visibility: wgpu::ShaderStages::COMPUTE,
      ty,
      count: None,
    });
    let bindings = wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries };
    self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      bind_group_layouts: &[Some(&self.device.create_bind_group_layout(&bindings))],
      ..Default::default()
    })
  }

  #[must_use]
  pub fn pipeline(
    &self,
    shader: &str,
    constants: &[(&str, f64)],
    layout: Option<&wgpu::PipelineLayout>,
  ) -> wgpu::ComputePipeline {
    let source = wgpu::ShaderSource::Wgsl(shader.into());
    let shader = wgpu::ShaderModuleDescriptor { label: None, source };

    self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
      label: None,
      layout,
      module: &self.device.create_shader_module(shader),
      entry_point: None,
      compilation_options: wgpu::PipelineCompilationOptions { constants, ..Default::default() },
      cache: None,
    })
  }

  #[must_use]
  pub fn buffer(&self, size: u64, usage: BufferUsages) -> wgpu::Buffer {
    self.device.create_buffer(&wgpu::BufferDescriptor {
      label: None,
      size,
      usage,
      mapped_at_creation: false,
    })
  }

  #[must_use]
  pub fn uniform(&self, contents: &[u8]) -> wgpu::Buffer {
    let usage = BufferUsages::UNIFORM;
    self.device.create_buffer_init(&BufferInitDescriptor { label: None, contents, usage })
  }

  #[must_use]
  pub fn texture(&self, [width, height]: [u16; 2]) -> wgpu::TextureView {
    let texture = self.device.create_texture(&wgpu::TextureDescriptor {
      label: None,
      size: wgpu::Extent3d {
        width: width.into(),
        height: height.into(),
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Rgba16Float,
      usage: TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// runs a shader
  pub fn run<const N: usize>(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::ComputePipeline,
    resources: [wgpu::BindingResource; N],
    [columns, rows]: [u32; 2],
  ) {
    let entries =
      numbered(resources, |binding, resource| wgpu::BindGroupEntry { binding, resource });
    let bindings = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: None,
      layout: &pipeline.get_bind_group_layout(0),
      entries: &entries,
    });

    let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &bindings, &[]);
    pass.dispatch_workgroups(columns, rows, 1);
  }
}

/// how many wgs of 8x8 cover whole picture
#[must_use]
pub fn tiles(size: [u16; 2]) -> [u32; 2] {
  size.map(|side| u32::from(side).div_ceil(8))
}

fn numbered<T, U, const N: usize>(items: [T; N], entry: impl Fn(u32, T) -> U) -> [U; N] {
  let mut binding = 0;
  items.map(|item| {
    let entry = entry(binding, item);
    binding += 1;
    entry
  })
}
