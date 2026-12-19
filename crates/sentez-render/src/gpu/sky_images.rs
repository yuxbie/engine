use crate::sky::Settings;
use wgpu::*;
const SIDE: u32 = 512;
pub struct Images {
    texture: Texture,
    pub view: TextureView,
    last: Option<Settings>,
}
impl Images {
    pub fn new(device: &Device) -> Self {
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("sky images"),
            size: Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 8,
            },
            mip_level_count: SIDE.ilog2() + 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            last: None,
        }
    }
    pub fn sync(&mut self, queue: &Queue, s: &Settings) {
        if self
            .last
            .as_ref()
            .is_some_and(|l| l.images == s.images && l.assets == s.assets)
        {
            return;
        }
        for (i, id) in s.images.iter().enumerate() {
            let mut bytes = load(s, id).unwrap_or_else(|| {
                let pixel = match id.as_str() {
                    "builtin://sky/clear" => [0, 0, 0, 1],
                    "builtin://sky/clouds" | "" if i < 6 => [0, 0, 0, 0],
                    "builtin://sky/sun" => [255, 242, 211, 255],
                    "builtin://sky/moon" => [210, 222, 255, 255],
                    _ => [0, 0, 0, 1],
                };
                pixel.repeat((SIDE * SIDE) as usize)
            });
            let mut size = SIDE;
            for mip in 0..=SIDE.ilog2() {
                queue.write_texture(
                    ImageCopyTexture {
                        texture: &self.texture,
                        mip_level: mip,
                        origin: Origin3d {
                            x: 0,
                            y: 0,
                            z: i as u32,
                        },
                        aspect: TextureAspect::All,
                    },
                    &bytes,
                    ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(4 * size),
                        rows_per_image: Some(size),
                    },
                    Extent3d {
                        width: size,
                        height: size,
                        depth_or_array_layers: 1,
                    },
                );
                if size > 1 {
                    bytes = super::texture_pack::downsample_kind(&bytes, size, 4, true);
                    size /= 2;
                }
            }
        }
        self.last = Some(s.clone());
    }
}
fn load(s: &Settings, id: &str) -> Option<Vec<u8>> {
    if id.starts_with("builtin://materials/") {
        let bytes = crate::BUILTINS.iter().find(|x| x.0 == id)?.2;
        return Some(
            image::load_from_memory(bytes)
                .ok()?
                .resize_exact(SIDE, SIDE, image::imageops::FilterType::Triangle)
                .into_rgba8()
                .into_raw(),
        );
    }
    let name = id.strip_prefix("project://")?;
    let root = s.assets.as_ref()?;
    if root.is_symlink() {
        return None;
    }
    let root = root.canonicalize().ok()?;
    let path = root.join(name).canonicalize().ok()?;
    if !path.starts_with(root) || !path.is_file() {
        return None;
    }
    let mut reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let mut limit = image::Limits::default();
    limit.max_image_width = Some(8192);
    limit.max_image_height = Some(8192);
    reader.limits(limit);
    Some(
        reader
            .decode()
            .ok()?
            .resize_exact(SIDE, SIDE, image::imageops::FilterType::Triangle)
            .into_rgba8()
            .into_raw(),
    )
}
