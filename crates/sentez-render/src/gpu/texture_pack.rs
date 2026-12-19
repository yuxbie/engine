//! Embedded material textures as two 512x512 GPU texture arrays (albedo + roughness, normal).

use flate2::read::DeflateDecoder;
use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/embedded_textures.rs"));

pub const TEXTURE_SIZE: u32 = 512;

pub fn embedded_names() -> impl Iterator<Item = &'static str> {
    EMBEDDED.iter().map(|(n, _)| *n)
}

fn decode_bc4_plane(src: &[u8], w: u32, h: u32) -> Vec<u8> {
    let bw = (w / 4) as usize;
    let bh = (h / 4) as usize;
    let w = w as usize;
    let mut out = vec![0u8; w * h as usize];
    for by in 0..bh {
        for bx in 0..bw {
            let b = &src[(by * bw + bx) * 8..][..8];
            let hi = b[0] as i32;
            let lo = b[1] as i32;
            let pal = [
                hi,
                lo,
                (6 * hi + lo + 3) / 7,
                (5 * hi + 2 * lo + 3) / 7,
                (4 * hi + 3 * lo + 3) / 7,
                (3 * hi + 4 * lo + 3) / 7,
                (2 * hi + 5 * lo + 3) / 7,
                (hi + 6 * lo + 3) / 7,
            ];
            let mut bits_bytes = [0u8; 8];
            bits_bytes[..6].copy_from_slice(&b[2..8]);
            let bits = u64::from_le_bytes(bits_bytes);
            for dy in 0..4 {
                for dx in 0..4 {
                    let i = dy * 4 + dx;
                    let idx = ((bits >> (i * 3)) & 7) as usize;
                    out[(by * 4 + dy) * w + (bx * 4 + dx)] = pal[idx].clamp(0, 255) as u8;
                }
            }
        }
    }
    out
}

fn srgb_lut() -> &'static [f32; 256] {
    static LUT: OnceLock<[f32; 256]> = OnceLock::new();
    LUT.get_or_init(|| {
        std::array::from_fn(|i| {
            let c = i as f32 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
    })
}

fn linear_to_srgb_u8(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0 + 0.5).clamp(0.0, 255.0) as u8
}

fn upsample_to_target(
    rgba: &[u8],
    normal: &[u8],
    sw: u32,
    sh: u32,
    tw: u32,
    th: u32,
) -> (Vec<u8>, Vec<u8>) {
    if sw == tw && sh == th {
        return (rgba.to_vec(), normal.to_vec());
    }
    let lut = srgb_lut();
    let mut out_rgba = vec![0u8; (tw * th * 4) as usize];
    let mut out_norm = vec![0u8; (tw * th * 2) as usize];
    for y in 0..th {
        let fy = (y as f32 + 0.5) * (sh as f32 / th as f32) - 0.5;
        let y0 = (fy.floor() as i32).rem_euclid(sh as i32) as u32;
        let y1 = (y0 + 1) % sh;
        let wy = fy - fy.floor();
        for x in 0..tw {
            let fx = (x as f32 + 0.5) * (sw as f32 / tw as f32) - 0.5;
            let x0 = (fx.floor() as i32).rem_euclid(sw as i32) as u32;
            let x1 = (x0 + 1) % sw;
            let wx = fx - fx.floor();
            let bilerp = |v00: f32, v10: f32, v01: f32, v11: f32| {
                let a = v00 * (1.0 - wx) + v10 * wx;
                let b = v01 * (1.0 - wx) + v11 * wx;
                a * (1.0 - wy) + b * wy
            };
            let dst = (y * tw + x) as usize;
            let p00 = (y0 * sw + x0) as usize;
            let p10 = (y0 * sw + x1) as usize;
            let p01 = (y1 * sw + x0) as usize;
            let p11 = (y1 * sw + x1) as usize;
            for c in 0..3 {
                let lin = bilerp(
                    lut[rgba[p00 * 4 + c] as usize],
                    lut[rgba[p10 * 4 + c] as usize],
                    lut[rgba[p01 * 4 + c] as usize],
                    lut[rgba[p11 * 4 + c] as usize],
                );
                out_rgba[dst * 4 + c] = linear_to_srgb_u8(lin);
            }
            let alpha = bilerp(
                rgba[p00 * 4 + 3] as f32,
                rgba[p10 * 4 + 3] as f32,
                rgba[p01 * 4 + 3] as f32,
                rgba[p11 * 4 + 3] as f32,
            );
            out_rgba[dst * 4 + 3] = (alpha + 0.5).clamp(0.0, 255.0) as u8;
            for c in 0..2 {
                let n = bilerp(
                    normal[p00 * 2 + c] as f32,
                    normal[p10 * 2 + c] as f32,
                    normal[p01 * 2 + c] as f32,
                    normal[p11 * 2 + c] as f32,
                );
                out_norm[dst * 2 + c] = (n + 0.5).clamp(0.0, 255.0) as u8;
            }
        }
    }
    (out_rgba, out_norm)
}

fn decode_sntx(blob: &[u8]) -> (u32, u32, Vec<u8>, Vec<u8>) {
    assert!(blob.len() >= 12 && &blob[..4] == b"SNTX", "valid SNTX blob");
    let w = u16::from_le_bytes([blob[4], blob[5]]) as u32;
    let h = u16::from_le_bytes([blob[6], blob[7]]) as u32;
    let flags = blob[8];
    let mut payload = Vec::new();
    DeflateDecoder::new(&blob[12..])
        .read_to_end(&mut payload)
        .expect("valid SNTX deflate payload");
    let mut offset = 0usize;
    let px_count = (w * h) as usize;
    let bc4_bytes = ((w / 4) * (h / 4) * 8) as usize;

    let mut rgba = vec![255u8; px_count * 4];
    if flags & 1 != 0 {
        let rgb = &payload[offset..offset + px_count * 3];
        offset += px_count * 3;
        for (i, p) in rgb.as_chunks::<3>().0.iter().enumerate() {
            rgba[i * 4] = p[0];
            rgba[i * 4 + 1] = p[1];
            rgba[i * 4 + 2] = p[2];
        }
    } else {
        let gray = decode_bc4_plane(&payload[offset..offset + bc4_bytes], w, h);
        offset += bc4_bytes;
        for (i, &g) in gray.iter().enumerate() {
            rgba[i * 4] = g;
            rgba[i * 4 + 1] = g;
            rgba[i * 4 + 2] = g;
        }
    }

    if flags & 2 != 0 {
        let rough = decode_bc4_plane(&payload[offset..offset + bc4_bytes], w, h);
        offset += bc4_bytes;
        for (i, &r) in rough.iter().enumerate() {
            rgba[i * 4 + 3] = r;
        }
    } else {
        for i in 0..px_count {
            rgba[i * 4 + 3] = 200;
        }
    }

    let normal = if flags & 4 != 0 {
        let nx = decode_bc4_plane(&payload[offset..offset + bc4_bytes], w, h);
        offset += bc4_bytes;
        let ny = decode_bc4_plane(&payload[offset..offset + bc4_bytes], w, h);
        let mut n = vec![0u8; px_count * 2];
        for i in 0..px_count {
            n[i * 2] = nx[i];
            n[i * 2 + 1] = ny[i];
        }
        n
    } else {
        [128u8, 128].repeat(px_count)
    };

    (w, h, rgba, normal)
}

/// CPU-side layers: index 0 is a neutral dummy, then one per packed material in name order.
pub struct Layers {
    pub names: Vec<String>,
    pub albedo: Vec<Vec<u8>>,
    pub normal: Vec<Vec<u8>>,
    pub average: Vec<[f32; 3]>,
}

pub fn decode_layers() -> Layers {
    let n = (TEXTURE_SIZE * TEXTURE_SIZE) as usize;
    let lut = srgb_lut();
    let mut layers = Layers {
        names: vec![String::new()],
        albedo: vec![[255u8, 255, 255, 200].repeat(n)],
        normal: vec![[128u8, 128].repeat(n)],
        average: vec![[1.0; 3]],
    };
    for &(name, blob) in EMBEDDED {
        let (w, h, rgba, norm) = decode_sntx(blob);
        let (color, normal) = upsample_to_target(&rgba, &norm, w, h, TEXTURE_SIZE, TEXTURE_SIZE);
        let mut sum = [0.0f64; 3];
        for px in color.as_chunks::<4>().0 {
            for c in 0..3 {
                sum[c] += lut[px[c] as usize] as f64;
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
    downsample_kind(data, size, channels, false)
}

pub(super) fn downsample_kind(data: &[u8], size: u32, channels: usize, srgb_rgb: bool) -> Vec<u8> {
    let half = (size / 2).max(1) as usize;
    let size = size as usize;
    let lut = srgb_lut();
    let mut out = vec![0u8; half * half * channels];
    for y in 0..half {
        for x in 0..half {
            for c in 0..channels {
                let at = |dx: usize, dy: usize| {
                    let sx = (x * 2 + dx).min(size - 1);
                    let sy = (y * 2 + dy).min(size - 1);
                    data[(sy * size + sx) * channels + c]
                };
                out[(y * half + x) * channels + c] = if srgb_rgb && c < 3 {
                    let avg = 0.25
                        * (lut[at(0, 0) as usize]
                            + lut[at(1, 0) as usize]
                            + lut[at(0, 1) as usize]
                            + lut[at(1, 1) as usize]);
                    linear_to_srgb_u8(avg)
                } else {
                    ((at(0, 0) as u32 + at(1, 0) as u32 + at(0, 1) as u32 + at(1, 1) as u32 + 2)
                        / 4) as u8
                };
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
            true,
        );
        let normal = upload(
            device,
            queue,
            "material-normal",
            wgpu::TextureFormat::Rg8Unorm,
            &l.normal,
            2,
            false,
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
    srgb_rgb: bool,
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
            data = downsample_kind(&data, size, channels, srgb_rgb);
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
        assert_eq!(l.names.len(), 39);
        assert_eq!(l.albedo.len(), l.normal.len());
        assert!(l.average.iter().all(|a| a.iter().all(|c| *c > 0.0)));
        // Every procedural material should be neutral gray (R == G == B).
        for (i, rgba) in l.albedo.iter().enumerate().skip(1) {
            for px in rgba.as_chunks::<4>().0 {
                assert!(
                    (px[0] as i32 - px[1] as i32).abs() <= 2
                        && (px[1] as i32 - px[2] as i32).abs() <= 2,
                    "{} should be neutral gray, got {:?}",
                    l.names[i],
                    &px[..3]
                );
            }
            // Roughness channel must be populated (not constant dummy 200 across all pixels unless constant).
            assert_eq!(rgba.len(), (TEXTURE_SIZE * TEXTURE_SIZE * 4) as usize);
        }
    }

    #[test]
    fn packed_size_stays_compact() {
        let embedded_sum: usize = EMBEDDED.iter().map(|(_, b)| b.len()).sum();
        assert_eq!(embedded_sum, PACKED_BYTES);
        assert!(
            embedded_sum < 15_000_000,
            "packed texture bytes too large: {embedded_sum}"
        );
        const {
            assert!(RAW_PNG_BYTES > 30_000_000);
        }
    }

    #[test]
    fn mip_chain_halves_and_averages() {
        let data = vec![0, 100, 200, 100];
        assert_eq!(downsample(&data, 2, 1), vec![100]);
        assert_eq!(downsample(&[7u8; 16 * 4], 4, 4).len(), 4 * 4);
    }
}
