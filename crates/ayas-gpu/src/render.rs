use crate::{
    atlas::GlyphAtlas,
    context::{GpuContext, GpuError},
    image::TextureStore,
    pipeline::Instance,
    render::{
        effects::{EffectPipelines, ImageGpu},
        layer::LayerCache,
        layer_pass::LayerContext,
        pipelines::{atlas_texture, shape_bind_layout, shape_pipeline, viewport_bind_group},
        shape_pass::submit_batches,
        text_pass::{DrawResources, FrameDraw, prepare, submit, submit_damage, text_bind_group},
    },
    target::OffscreenTarget,
    text::TextPipeline,
};
use ayas_scene::{Color, DisplayList, Rect, text::FontCatalog};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;

mod blit;
mod damage;
mod effects;
mod layer;
mod layer_pass;
mod pipelines;
mod shape_pass;
mod text_pass;

pub(super) use pipelines::clear_load;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Viewport {
    size: [f32; 2],
}

/// Counts rendered and skipped operations for one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RenderStats {
    /// Number of rectangle instances submitted.
    pub rects: usize,
    /// Number of non-empty pipeline/scissor batches submitted.
    pub batches: usize,
    /// Number of unsupported operations skipped.
    pub skipped: usize,
    /// Number of rendered glyphs.
    pub text_glyphs: usize,
    /// Number of text runs.
    pub text_runs: usize,
    /// Number of glyphs without a catalog font or raster image.
    pub missing_glyphs: usize,
    /// Number of rendered shadows.
    pub shadows: usize,
    /// Number of rendered layers.
    pub layers_rendered: usize,
    /// Number of reused layers.
    pub layers_cached: usize,
    /// Number of rendered images.
    pub images: usize,
    /// Number of missing image references.
    pub missing_images: usize,
    /// Number of clipped damage rectangles painted into a persistent frame.
    pub damage_rects: usize,
    /// Whether this frame repainted the complete target.
    pub full_redraw: bool,
}

#[derive(Clone, Copy)]
pub(super) struct FrameRequest<'a> {
    pub target: &'a wgpu::TextureView,
    pub width: u32,
    pub height: u32,
    pub clear: Color,
    pub list: &'a DisplayList,
    pub catalog: &'a FontCatalog,
    pub textures: Option<&'a TextureStore>,
    pub depth: u8,
}

/// Instanced rounded-rectangle and glyph renderer for sRGB targets.
pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    clear_pipeline: wgpu::RenderPipeline,
    blits: HashMap<wgpu::TextureFormat, blit::BlitPipeline>,
    format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    text_pipeline: TextPipeline,
    effects: EffectPipelines,
    image_cache: HashMap<String, ImageGpu>,
    layers: LayerCache,
    layer_viewport: Option<[u32; 2]>,
    atlas: GlyphAtlas,
    atlas_texture: wgpu::Texture,
    atlas_view: wgpu::TextureView,
    atlas_sampler: wgpu::Sampler,
    uploaded_rasterizations: usize,
}

impl Renderer {
    /// Creates rounded-rectangle and textured glyph pipelines plus the R8 atlas.
    pub fn new(ctx: &GpuContext) -> Self {
        Self::with_format(ctx, wgpu::TextureFormat::Rgba8UnormSrgb)
    }

    /// Creates rendering pipelines compatible with a specific render target format.
    pub fn with_format(ctx: &GpuContext, format: wgpu::TextureFormat) -> Self {
        let layout = shape_bind_layout(ctx);
        let pipeline = shape_pipeline(ctx, &layout, format, true);
        let clear_pipeline = shape_pipeline(ctx, &layout, format, false);
        let atlas = GlyphAtlas::default();
        let atlas_texture = atlas_texture(ctx, atlas.size);
        let atlas_view = atlas_texture.create_view(&Default::default());
        // Nearest alpha sampling preserves glyph texels; clamp prevents atlas-edge wrap.
        let atlas_sampler = ctx.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ayas glyph nearest sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        Self {
            pipeline,
            clear_pipeline,
            blits: HashMap::new(),
            format,
            layout,
            text_pipeline: TextPipeline::with_format(ctx, format),
            effects: EffectPipelines::with_format(ctx, format),
            image_cache: HashMap::new(),
            layers: LayerCache::default(),
            layer_viewport: None,
            atlas,
            atlas_texture,
            atlas_view,
            atlas_sampler,
            uploaded_rasterizations: 0,
        }
    }

    /// Returns the output format configured for this renderer.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Returns the number of glyphs currently cached in the atlas.
    pub fn atlas_entry_count(&self) -> usize {
        self.atlas.cache.len()
    }

    /// Invalidates all cached offscreen layer textures.
    pub fn invalidate_layers(&mut self) {
        self.layers.clear();
    }

    /// Renders ordered scene operations with catalog fonts and optional image sources.
    #[allow(
        clippy::too_many_arguments,
        reason = "matches the documented frame rendering API"
    )]
    pub fn render_frame(
        &mut self,
        ctx: &GpuContext,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        clear: Color,
        list: &DisplayList,
        catalog: &FontCatalog,
        textures: Option<&TextureStore>,
    ) -> Result<RenderStats, GpuError> {
        let next_viewport = [width, height];
        if self.layer_viewport != Some(next_viewport) {
            self.layers.clear();
            self.layer_viewport = Some(next_viewport);
        }
        let mut stats = self.render_frame_depth(
            ctx,
            FrameRequest {
                target: target_view,
                width,
                height,
                clear,
                list,
                catalog,
                textures,
                depth: 0,
            },
        )?;
        stats.full_redraw = true;
        Ok(stats)
    }

    /// Repaints clipped damage rectangles into a previously initialized frame target.
    #[expect(
        clippy::too_many_arguments,
        reason = "matches the documented incremental frame API"
    )]
    pub fn render_damage(
        &mut self,
        ctx: &GpuContext,
        frame_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        clear: Color,
        list: &DisplayList,
        catalog: &FontCatalog,
        textures: Option<&TextureStore>,
        rects: &[Rect],
    ) -> Result<RenderStats, GpuError> {
        if width == 0 || height == 0 {
            return Err(GpuError::Unsupported(
                "render dimensions must be non-zero".into(),
            ));
        }
        let damage = damage::pixel_damage(rects, width, height);
        if damage.is_empty() {
            return Ok(RenderStats::default());
        }
        let next_viewport = [width, height];
        if self.layer_viewport != Some(next_viewport) {
            self.layers.clear();
            self.layer_viewport = Some(next_viewport);
        }
        let viewport = Rect {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        };
        let mut prepared = prepare(&mut self.atlas, catalog, list, viewport, textures);
        layer_pass::resolve(
            self,
            &mut prepared,
            LayerContext {
                ctx,
                catalog,
                textures,
                viewport,
                depth: 0,
            },
        )?;
        self.submit_damage_prepared(
            ctx,
            FrameRequest {
                target: frame_view,
                width,
                height,
                clear,
                list,
                catalog,
                textures,
                depth: 0,
            },
            &damage,
            prepared,
        )
    }

    fn submit_damage_prepared(
        &mut self,
        ctx: &GpuContext,
        frame: FrameRequest<'_>,
        damage: &[Rect],
        prepared: crate::render::text_pass::PreparedFrame,
    ) -> Result<RenderStats, GpuError> {
        let FrameRequest {
            target,
            width,
            height,
            clear,
            textures,
            ..
        } = frame;
        if self.atlas.rasterizations != self.uploaded_rasterizations {
            self.upload_atlas(ctx);
        }
        if let Some(textures) = textures {
            self.upload_images(ctx, textures, &prepared.draws);
        }
        let shape_group = viewport_bind_group(ctx, &self.layout, width, height);
        let text_group = text_bind_group(
            ctx,
            &self.text_pipeline.layout,
            &self.atlas_view,
            &self.atlas_sampler,
            width,
            height,
        );
        let shadow_group = viewport_bind_group(ctx, &self.effects.shadow_layout, width, height);
        submit_damage(
            DrawResources {
                ctx,
                shape: &self.pipeline,
                clear_shape: &self.clear_pipeline,
                text: &self.text_pipeline,
                effects: &self.effects,
                target,
                width,
                height,
                shape_group: &shape_group,
                text_group: &text_group,
                shadow_group: &shadow_group,
                images: &self.image_cache,
                layers: &self.layers,
            },
            clear,
            &prepared.draws,
            damage,
        );
        let mut stats = prepared.stats;
        stats.damage_rects = damage.len();
        Ok(stats)
    }

    /// Blits a frame texture to a target with matching surface format.
    #[expect(
        clippy::too_many_arguments,
        reason = "matches the documented surface blit API"
    )]
    pub fn blit_frame(
        &mut self,
        ctx: &GpuContext,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        frame_view: &wgpu::TextureView,
        frame_format: wgpu::TextureFormat,
    ) -> Result<(), GpuError> {
        self.blits
            .entry(self.format)
            .or_insert_with(|| blit::BlitPipeline::new(ctx, self.format))
            .render(blit::BlitRequest {
                ctx,
                target: target_view,
                width,
                height,
                frame: frame_view,
                frame_format,
            })
    }

    fn render_frame_depth(
        &mut self,
        ctx: &GpuContext,
        frame: FrameRequest<'_>,
    ) -> Result<RenderStats, GpuError> {
        let FrameRequest {
            target: _,
            width,
            height,
            clear: _,
            list,
            catalog,
            textures,
            depth,
        } = frame;
        if width == 0 || height == 0 {
            return Err(GpuError::Unsupported(
                "render dimensions must be non-zero".into(),
            ));
        }
        let viewport = Rect {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        };
        let mut prepared = prepare(&mut self.atlas, catalog, list, viewport, textures);
        layer_pass::resolve(
            self,
            &mut prepared,
            LayerContext {
                ctx,
                catalog,
                textures,
                viewport,
                depth,
            },
        )?;
        Ok(self.submit_prepared(ctx, frame, prepared))
    }

    fn submit_prepared(
        &mut self,
        ctx: &GpuContext,
        frame: FrameRequest<'_>,
        prepared: crate::render::text_pass::PreparedFrame,
    ) -> RenderStats {
        let FrameRequest {
            target,
            width,
            height,
            clear,
            textures,
            ..
        } = frame;
        if self.atlas.rasterizations != self.uploaded_rasterizations {
            self.upload_atlas(ctx);
        }
        if let Some(textures) = textures {
            self.upload_images(ctx, textures, &prepared.draws);
        }
        let shape_group = viewport_bind_group(ctx, &self.layout, width, height);
        let text_group = text_bind_group(
            ctx,
            &self.text_pipeline.layout,
            &self.atlas_view,
            &self.atlas_sampler,
            width,
            height,
        );
        let shadow_group = viewport_bind_group(ctx, &self.effects.shadow_layout, width, height);
        submit(
            DrawResources {
                ctx,
                shape: &self.pipeline,
                clear_shape: &self.clear_pipeline,
                text: &self.text_pipeline,
                effects: &self.effects,
                target,
                width,
                height,
                shape_group: &shape_group,
                text_group: &text_group,
                shadow_group: &shadow_group,
                images: &self.image_cache,
                layers: &self.layers,
            },
            clear,
            &prepared.draws,
        );
        prepared.stats
    }

    fn upload_images(&mut self, ctx: &GpuContext, store: &TextureStore, draws: &[FrameDraw]) {
        for draw in draws {
            let FrameDraw::Image { source: id, .. } = draw else {
                continue;
            };
            let Some(source) = store.get(id) else {
                continue;
            };
            let checksum = crate::image::checksum_rgba(&source.rgba);
            let is_current = self
                .image_cache
                .get(id)
                .is_some_and(|gpu| gpu.matches(source, checksum));
            if !is_current {
                self.image_cache
                    .insert(id.clone(), ImageGpu::upload(ctx, source));
            }
        }
    }

    fn upload_atlas(&mut self, ctx: &GpuContext) {
        ctx.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.atlas_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &self.atlas.pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.atlas.size),
                rows_per_image: Some(self.atlas.size),
            },
            wgpu::Extent3d {
                width: self.atlas.size,
                height: self.atlas.size,
                depth_or_array_layers: 1,
            },
        );
        self.uploaded_rasterizations = self.atlas.rasterizations;
    }

    /// Renders without external font or image resources.
    #[allow(clippy::too_many_arguments, reason = "matches the renderer target API")]
    pub fn render(
        &mut self,
        ctx: &GpuContext,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        clear: Color,
        list: &DisplayList,
    ) -> Result<RenderStats, GpuError> {
        self.render_frame(
            ctx,
            target_view,
            width,
            height,
            clear,
            list,
            &FontCatalog::default(),
            None,
        )
    }

    /// Renders manual instances, including border data not carried by scene Rect ops.
    #[allow(
        clippy::too_many_arguments,
        reason = "matches the documented render-to-readback API"
    )]
    pub fn render_instances_to_rgba(
        &self,
        ctx: &GpuContext,
        width: u32,
        height: u32,
        clear: Color,
        instances: &[Instance],
    ) -> Result<(Vec<u8>, RenderStats), GpuError> {
        let target = OffscreenTarget::new(&ctx.device, width, height)?;
        let group = viewport_bind_group(ctx, &self.layout, width, height);
        let batch = crate::plan::DrawBatch {
            scissor: None,
            instances: instances.to_vec(),
        };
        submit_batches(
            ctx,
            &self.pipeline,
            &target.view,
            width,
            height,
            clear,
            &group,
            &[batch],
        );
        let pixels = target.read_rgba(&ctx.device, &ctx.queue)?;
        Ok((
            pixels,
            RenderStats {
                rects: instances.len(),
                batches: usize::from(!instances.is_empty()),
                ..RenderStats::default()
            },
        ))
    }

    /// Renders a frame into a tightly packed RGBA8 sRGB image.
    #[allow(
        clippy::too_many_arguments,
        reason = "matches render_frame resource inputs"
    )]
    pub fn render_frame_to_rgba(
        &mut self,
        ctx: &GpuContext,
        width: u32,
        height: u32,
        clear: Color,
        list: &DisplayList,
        catalog: &FontCatalog,
        textures: Option<&TextureStore>,
    ) -> Result<(Vec<u8>, RenderStats), GpuError> {
        let target = OffscreenTarget::new(&ctx.device, width, height)?;
        let stats = self.render_frame(
            ctx,
            &target.view,
            width,
            height,
            clear,
            list,
            catalog,
            textures,
        )?;
        let pixels = target.read_rgba(&ctx.device, &ctx.queue)?;
        Ok((pixels, stats))
    }

    /// Renders an image without external font or image resources.
    #[allow(
        clippy::too_many_arguments,
        reason = "matches the render-frame output API"
    )]
    pub fn render_to_rgba(
        &mut self,
        ctx: &GpuContext,
        width: u32,
        height: u32,
        clear: Color,
        list: &DisplayList,
    ) -> Result<(Vec<u8>, RenderStats), GpuError> {
        self.render_frame_to_rgba(
            ctx,
            width,
            height,
            clear,
            list,
            &FontCatalog::default(),
            None,
        )
    }
}
