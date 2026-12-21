//! The mipmaps of a texture on the GPU (shaders/wgsl/mips.wgsl): the counterpart of the
//! `generateMipmaps` blit of Metal, which wgpu does not have.

use super::gpu::Gpu;
use crate::Error;

/// Encodes the mipmaps of every layer of `texture` from its level 0. The texture needs the
/// usages `TEXTURE_BINDING` and `RENDER_ATTACHMENT`.
pub(crate) fn generate(
    gpu: &Gpu,
    encoder: &mut wgpu::CommandEncoder,
    texture: &wgpu::Texture,
) -> Result<(), Error> {
    let levels = texture.mip_level_count();
    if levels < 2 {
        return Ok(());
    }
    let format = texture.format();
    let pipeline = gpu.mip_pipeline(format)?;
    let layers = texture.depth_or_array_layers();
    for layer in 0..layers {
        let view = |level: u32| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                label: Some("render3d mip"),
                format: Some(format),
                dimension: Some(wgpu::TextureViewDimension::D2),
                usage: None,
                aspect: wgpu::TextureAspect::All,
                base_mip_level: level,
                mip_level_count: Some(1),
                base_array_layer: layer,
                array_layer_count: Some(1),
            })
        };
        for level in 1..levels {
            let source = view(level - 1);
            let target = view(level);
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("render3d mip"),
                layout: &gpu.mips.group,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&source),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&gpu.samplers.clamp),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("render3d mipmaps"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
    Ok(())
}
