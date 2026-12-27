//! Draws a `DrawList` with the graphics card.
use scene::{DrawList, PAGE, Quad};
use wgpu::*;

pub struct Gpu {
    device: Device,
    queue: Queue,
    pipeline: RenderPipeline,
    view: Buffer,
    bind: BindGroup,
    quads: Buffer,
    bytes: Vec<u8>,
    format: TextureFormat,
    /// The card's name, for the log.
    pub name: String,
}

/// A window's surface.
pub struct Screen {
    surface: Surface<'static>,
    config: SurfaceConfiguration,
}

fn instance() -> Instance {
    Instance::new(InstanceDescriptor::new_without_display_handle_from_env())
}

impl Gpu {
    /// For a window. Fails if there is no usable graphics driver.
    pub fn window(
        target: impl Into<SurfaceTarget<'static>>,
        w: u32,
        h: u32,
        pages: &[Vec<u8>],
    ) -> Result<(Gpu, Screen), String> {
        let instance = instance();
        let surface = instance.create_surface(target).map_err(|e| e.to_string())?;
        let adapter = adapter(&instance, Some(&surface))?;
        let caps = surface.get_capabilities(&adapter);
        // The art is already in screen values, so no conversion is wanted.
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
            .ok_or("no plain 8-bit surface format")?;
        let mut config =
            surface.get_default_config(&adapter, w.max(1), h.max(1)).ok_or("the surface cannot be used")?;
        config.format = format;
        config.present_mode = PresentMode::AutoVsync;
        let gpu = Gpu::new(&adapter, format, pages)?;
        surface.configure(&gpu.device, &config);
        Ok((gpu, Screen { surface, config }))
    }

    /// Without a window, for tests.
    #[cfg(feature = "proof")]
    pub fn offscreen(pages: &[Vec<u8>]) -> Result<Gpu, String> {
        let adapter = adapter(&instance(), None)?;
        Gpu::new(&adapter, TextureFormat::Rgba8Unorm, pages)
    }

    fn new(adapter: &Adapter, format: TextureFormat, pages: &[Vec<u8>]) -> Result<Gpu, String> {
        let desc = DeviceDescriptor {
            required_limits: Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&desc)).map_err(|e| e.to_string())?;
        let size = Extent3d { width: PAGE as u32, height: PAGE as u32, depth_or_array_layers: pages.len() as u32 };
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("pages"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (i, p) in pages.iter().enumerate() {
            queue.write_texture(
                TexelCopyTextureInfo { origin: Origin3d { x: 0, y: 0, z: i as u32 }, ..texture.as_image_copy() },
                p,
                TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(PAGE as u32 * 4), rows_per_image: None },
                Extent3d { depth_or_array_layers: 1, ..size },
            );
        }
        let view = device.create_buffer(&BufferDescriptor {
            label: Some("view"),
            size: 16,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: false },
                        view_dimension: TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let bind = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                BindGroupEntry { binding: 0, resource: view.as_entire_binding() },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&texture.create_view(&TextureViewDescriptor {
                        dimension: Some(TextureViewDimension::D2Array),
                        ..Default::default()
                    })),
                },
            ],
        });
        let module = device.create_shader_module(include_wgsl!("quads.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("quads"),
            layout: Some(&device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            })),
            vertex: VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: Quad::BYTES as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &vertex_attr_array![0 => Sint16x4, 1 => Uint16x4, 2 => Uint16x2, 3 => Uint8x4, 4 => Unorm8x4, 5 => Uint8x4],
                })],
            },
            primitive: PrimitiveState { topology: PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format, blend: Some(BlendState::ALPHA_BLENDING), write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let info = adapter.get_info();
        let quads = room(&device, 16384);
        Ok(Gpu {
            device,
            queue,
            pipeline,
            view,
            bind,
            quads,
            bytes: vec![],
            format,
            name: format!("{} ({:?})", info.name, info.backend),
        })
    }

    fn draw(&mut self, list: &DrawList, target: &TextureView) -> CommandEncoder {
        self.bytes.clear();
        for q in &list.quads {
            q.write(&mut self.bytes);
        }
        if self.bytes.len() as u64 > self.quads.size() {
            self.quads = room(&self.device, list.quads.len().next_power_of_two());
        }
        self.queue.write_buffer(&self.quads, 0, &self.bytes);
        let size = [list.size.0 as f32, list.size.1 as f32, 0.0, 0.0];
        self.queue.write_buffer(&self.view, 0, &size.map(f32::to_le_bytes).concat());
        // A plain ground over the whole screen is what a card does for nothing.
        let ground = list.quads.first().filter(|q| q.is_ground(list.size));
        let clear = ground.map_or(Color::BLACK, |q| {
            let [r, g, b, _] = q.tint.map(|v| v as f64 / 255.0);
            Color { r, g, b, a: 1.0 }
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: LoadOp::Clear(clear), store: StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, self.quads.slice(..));
            pass.draw(0..8, ground.is_some() as u32..list.quads.len() as u32);
        }
        enc
    }

    /// Draw and read back RGBA rows.
    pub fn picture(&mut self, list: &DrawList) -> Vec<u8> {
        let (w, h) = (list.size.0 as u32, list.size.1 as u32);
        let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let out = self.device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: self.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let mut enc = self.draw(list, &out.create_view(&Default::default()));
        let row = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buf = self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        enc.copy_texture_to_buffer(
            out.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buf,
                layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            size,
        );
        self.queue.submit([enc.finish()]);
        buf.slice(..).map_async(MapMode::Read, |r| r.expect("readable"));
        self.device.poll(PollType::wait_indefinitely()).expect("the device answers");
        let data = buf.slice(..).get_mapped_range().expect("mapped");
        let mut px: Vec<u8> = data.chunks(row as usize).flat_map(|r| r[..w as usize * 4].to_vec()).collect();
        if self.format == TextureFormat::Bgra8Unorm {
            px.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
        }
        px
    }
}

fn adapter(instance: &Instance, surface: Option<&Surface<'static>>) -> Result<Adapter, String> {
    let o = RequestAdapterOptions {
        // Flat pictures are little work: the chip that spares the battery will do.
        // WGPU_POWER_PREF=high asks for the stronger one.
        power_preference: PowerPreference::from_env().unwrap_or(PowerPreference::LowPower),
        compatible_surface: surface,
        ..Default::default()
    };
    pollster::block_on(instance.request_adapter(&o)).map_err(|e| e.to_string())
}
fn room(device: &Device, quads: usize) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("quads"),
        size: (quads * Quad::BYTES) as u64,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Screen {
    pub fn resize(&mut self, gpu: &Gpu, w: u32, h: u32) {
        (self.config.width, self.config.height) = (w.max(1), h.max(1));
        self.surface.configure(&gpu.device, &self.config);
    }
    /// False if the picture did not reach the screen.
    pub fn show(&mut self, gpu: &mut Gpu, list: &DrawList) -> bool {
        use CurrentSurfaceTexture::*;
        let (frame, stale) = match self.surface.get_current_texture() {
            Success(t) => (t, false),
            Suboptimal(t) => (t, true),
            Outdated | Lost => {
                self.surface.configure(&gpu.device, &self.config);
                return false;
            }
            _ => return false,
        };
        let enc = gpu.draw(list, &frame.texture.create_view(&Default::default()));
        gpu.queue.submit([enc.finish()]);
        gpu.queue.present(frame);
        if stale {
            self.surface.configure(&gpu.device, &self.config);
        }
        true
    }
}
