//! Packs downloaded CC0 sets into the engine's compact texture files.
//! `<Name>.color.png`: RGB albedo + roughness in alpha. `<Name>.normal.png`: tangent-space x in luma, y in alpha.

use image::imageops::{resize, FilterType};
use image::{GrayAlphaImage, ImageReader, LumaA, Rgba, RgbaImage};
use std::path::{Path, PathBuf};

const SIZE: u32 = 256;

fn find(dir: &Path, suffix: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(suffix))
        })
}

fn load(path: &Path) -> image::RgbaImage {
    let img = ImageReader::open(path)
        .unwrap()
        .decode()
        .unwrap()
        .to_rgba8();
    resize(&img, SIZE, SIZE, FilterType::Lanczos3)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (root, list, out) = (Path::new(&args[0]), &args[1], Path::new(&args[2]));
    std::fs::create_dir_all(out).unwrap();
    for line in std::fs::read_to_string(list).unwrap().lines() {
        let Some((name, id)) = line.split_once(' ') else {
            continue;
        };
        let dir = root.join(id);
        let color = load(&find(&dir, "_Color.jpg").expect("color map"));
        let normal = find(&dir, "_NormalGL.jpg").map(|p| load(&p));
        let rough = find(&dir, "_Roughness.jpg").map(|p| load(&p));
        let mut packed = RgbaImage::new(SIZE, SIZE);
        for (x, y, px) in packed.enumerate_pixels_mut() {
            let c = color.get_pixel(x, y);
            let r = rough.as_ref().map_or(200, |r| r.get_pixel(x, y)[0]);
            *px = Rgba([c[0], c[1], c[2], r]);
        }
        packed.save(out.join(format!("{name}.color.png"))).unwrap();
        let mut n = GrayAlphaImage::new(SIZE, SIZE);
        for (x, y, px) in n.enumerate_pixels_mut() {
            *px = match &normal {
                Some(n) => {
                    let p = n.get_pixel(x, y);
                    LumaA([p[0], p[1]])
                }
                None => LumaA([128, 128]),
            };
        }
        n.save(out.join(format!("{name}.normal.png"))).unwrap();
        println!("{name} <- {id}");
    }
}
