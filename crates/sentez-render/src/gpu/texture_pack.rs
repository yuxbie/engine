//! Embedded CC0 material textures as two GPU texture arrays (albedo + roughness, normal).

use std::collections::HashMap;
use std::io::Cursor;

include!(concat!(env!("OUT_DIR"), "/embedded_textures.rs"));

pub const TEXTURE_SIZE: u32 = 256;

pub fn embedded_names() -> impl Iterator<Item = &'static str> {
    EMBEDDED
        .iter()
        .filter_map(|(n, _)| n.strip_suffix(".color.png"))
}

fn embedded(name: &str) -> Option<&'static [u8]> {
    EMBEDDED.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)
}

fn decode(bytes: &[u8]) -> (u32, usize, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(bytes))
        .read_info()
        .expect("embedded texture is a valid PNG");
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("PNG frame");
    buf.truncate(info.buffer_size());
    (info.width, info.color_type.samples(), buf)
}

/// CPU-side layers: index 0 is a neutral dummy, then one per packed material in name order.
pub struct Layers {
    pub names: Vec<String>,
    pub albedo: Vec<Vec<u8>>,
    pub normal: Vec<Vec<u8>>,
    pub average: Vec<[f32; 3]>,
}

fn srgb_to_linear(v: u8) -> f32 {
    (v as f32 / 255.0).powf(2.2)
}

pub fn decode_layers() -> Layers {
    let n = (TEXTURE_SIZE * TEXTURE_SIZE) as usize;
    let mut layers = Layers {
        names: vec![String::new()],
        albedo: vec![[255u8, 255, 255, 200].repeat(n)],
        normal: vec![[128u8, 128].repeat(n)],
        average: vec![[1.0; 3]],
    };
    for name in embedded_names() {
        let (w, ch, color) = decode(embedded(&format!("{name}.color.png")).unwrap());
        assert!(w == TEXTURE_SIZE && ch == 4, "{name} color layout");
        let normal = match embedded(&format!("{name}.normal.png")) {
            Some(b) => {
                let (nw, nch, d) = decode(b);
                assert!(nw == TEXTURE_SIZE && nch == 2, "{name} normal layout");
                d
            }
            None => [128u8, 128].repeat(n),
        };
        let mut sum = [0.0f64; 3];
        for px in color.as_chunks::<4>().0 {
            for c in 0..3 {
                sum[c] += srgb_to_linear(px[c]) as f64;
            }
        }
        layers.average.push(sum.map(|s| (s / n as f64) as f32));
        layers.names.push(name.to_string());
        layers.albedo.push(color);
        layers.normal.push(normal);
    }
    layers
}

pub fn downsample(data: &[u8], size: u32, channels: usize) -> Vec<u8> {
    let half = (size / 2).max(1) as usize;
    let size = size as usize;
    let mut out = vec![0u8; half * half * channels];
    for y in 0..half {
        for x in 0..half {
            for c in 0..channels {
                let at = |dx: usize, dy: usize| {
                    let sx = (x * 2 + dx).min(size - 1);
                    let sy = (y * 2 + dy).min(size - 1);
                    data[(sy * size + sx) * channels + c] as u32
                };
                out[(y * half + x) * channels + c] =
                    ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8;
            }
        }
    }
    out
}

pub struct TexturePack {
    pub albedo: wgpu::TextureView,
    pub normal: wgpu::TextureView,
    layers: HashMap<String, u32>,
    average: Vec<[f32; 3]>,
}

impl TexturePack {
    pub fn load(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let l = decode_layers();
        let albedo = upload(
            device,
            queue,
            "material-albedo",
            wgpu::TextureFormat::Rgba8UnormSrgb,
            &l.albedo,
            4,
        );
        let normal = upload(
            device,
            queue,
            "material-normal",
            wgpu::TextureFormat::Rg8Unorm,
            &l.normal,
            2,
        );
        let layers = l
            .names
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, n)| (n.clone(), i as u32))
            .collect();
        Self {
            albedo,
            normal,
            layers,
            average: l.average,
        }
    }

    pub fn layer_of(&self, name: &str) -> Option<u32> {
        self.layers.get(name).copied()
    }

    pub fn average(&self, layer: u32) -> [f32; 3] {
        self.average[layer as usize]
    }
}

fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    format: wgpu::TextureFormat,
    layers: &[Vec<u8>],
    channels: usize,
) -> wgpu::TextureView {
    let mips = TEXTURE_SIZE.ilog2() + 1;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: TEXTURE_SIZE,
            height: TEXTURE_SIZE,
            depth_or_array_layers: layers.len() as u32,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (layer, base) in layers.iter().enumerate() {
        let mut data = base.clone();
        let mut size = TEXTURE_SIZE;
        for mip in 0..mips {
            queue.write_texture(
                wgpu::ImageCopyTexture {
                    texture: &texture,
                    mip_level: mip,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &data,
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(size * channels as u32),
                    rows_per_image: Some(size),
                },
                wgpu::Extent3d {
                    width: size,
                    height: size,
                    depth_or_array_layers: 1,
                },
            );
            data = downsample(&data, size, channels);
            size = (size / 2).max(1);
        }
    }
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_decode_with_dummy_first() {
        let l = decode_layers();
        assert_eq!(l.names[0], "");
        assert!(l.names.len() > 30);
        assert_eq!(l.albedo.len(), l.normal.len());
        assert!(l.average.iter().all(|a| a.iter().all(|c| *c > 0.0)));
    }

    #[test]
    fn mip_chain_halves_and_averages() {
        let data = vec![0, 100, 200, 100];
        assert_eq!(downsample(&data, 2, 1), vec![100]);
        assert_eq!(downsample(&[7u8; 16 * 4], 4, 4).len(), 4 * 4);
    }
}
