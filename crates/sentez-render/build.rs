//! Packs material textures from `data/materials/textures/` into compact `.sntx` blobs at build
//! time so adding/replacing textures following `data/materials/README.md` needs no Rust edits.

use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Cursor, Write as _};
use std::path::{Path, PathBuf};

const MAX_SIZE: u32 = 512;

fn decode_png(bytes: &[u8]) -> (u32, u32, usize, Vec<u8>) {
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().expect("valid PNG");
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("PNG frame");
    buf.truncate(info.buffer_size());
    (info.width, info.height, info.color_type.samples(), buf)
}

fn srgb_to_linear_f(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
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

fn resize_channels(
    src: &[u8],
    sw: u32,
    sh: u32,
    tw: u32,
    th: u32,
    ch: usize,
    srgb: bool,
) -> Vec<u8> {
    if sw == tw && sh == th {
        return src.to_vec();
    }
    let mut out = vec![0u8; (tw * th) as usize * ch];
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
            let idx = |px: u32, py: u32, c: usize| ((py * sw + px) as usize) * ch + c;
            for c in 0..ch {
                let sample = |px: u32, py: u32| {
                    let v = src[idx(px, py, c)];
                    if srgb {
                        srgb_to_linear_f(v)
                    } else {
                        v as f32 / 255.0
                    }
                };
                let a = sample(x0, y0) * (1.0 - wx) + sample(x1, y0) * wx;
                let b = sample(x0, y1) * (1.0 - wx) + sample(x1, y1) * wx;
                let v = a * (1.0 - wy) + b * wy;
                out[((y * tw + x) as usize) * ch + c] = if srgb {
                    linear_to_srgb_u8(v)
                } else {
                    (v * 255.0 + 0.5).clamp(0.0, 255.0) as u8
                };
            }
        }
    }
    out
}

fn encode_bc4_plane(plane: &[u8], w: u32, h: u32) -> Vec<u8> {
    let bw = (w / 4) as usize;
    let bh = (h / 4) as usize;
    let mut out = Vec::with_capacity(bw * bh * 8);
    let w = w as usize;
    for by in 0..bh {
        for bx in 0..bw {
            let mut vals = [0u8; 16];
            let (mut lo, mut hi) = (255u8, 0u8);
            for dy in 0..4 {
                for dx in 0..4 {
                    let v = plane[(by * 4 + dy) * w + (bx * 4 + dx)];
                    vals[dy * 4 + dx] = v;
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
            if lo == hi {
                out.extend_from_slice(&[hi, lo, 0, 0, 0, 0, 0, 0]);
                continue;
            }
            let hi_i = hi as i32;
            let lo_i = lo as i32;
            let pal = [
                hi_i,
                lo_i,
                (6 * hi_i + lo_i + 3) / 7,
                (5 * hi_i + 2 * lo_i + 3) / 7,
                (4 * hi_i + 3 * lo_i + 3) / 7,
                (3 * hi_i + 4 * lo_i + 3) / 7,
                (2 * hi_i + 5 * lo_i + 3) / 7,
                (hi_i + 6 * lo_i + 3) / 7,
            ];
            let mut bits = 0u64;
            for (i, &v) in vals.iter().enumerate() {
                let vi = v as i32;
                let mut best_idx = 0u64;
                let mut best_err = i32::MAX;
                for (pi, &pv) in pal.iter().enumerate() {
                    let err = (vi - pv).abs();
                    if err < best_err {
                        best_err = err;
                        best_idx = pi as u64;
                    }
                }
                bits |= best_idx << (i * 3);
            }
            out.push(hi);
            out.push(lo);
            out.extend_from_slice(&bits.to_le_bytes()[..6]);
        }
    }
    out
}

fn load_target_sizes(materials_toml: &Path) -> (u32, HashMap<String, u32>) {
    let text = std::fs::read_to_string(materials_toml).unwrap_or_default();
    let Ok(root) = toml::from_str::<toml::Table>(&text) else {
        return (MAX_SIZE, HashMap::new());
    };
    let clamp_size = |v: i64| -> u32 {
        let s = (v as u32).clamp(4, MAX_SIZE);
        (s / 4) * 4
    };
    let default_size = root
        .get("default")
        .and_then(|v| v.as_table())
        .and_then(|t| t.get("texture_size"))
        .and_then(|v| v.as_integer())
        .map_or(MAX_SIZE, clamp_size);
    let mut map = HashMap::new();
    if let Some(mats) = root.get("material").and_then(|v| v.as_table()) {
        for (k, v) in mats {
            if let Some(s) = v
                .as_table()
                .and_then(|t| t.get("texture_size"))
                .and_then(|v| v.as_integer())
            {
                map.insert(k.clone(), clamp_size(s));
            }
        }
    }
    (default_size, map)
}

mod ui_tokens;
fn main() {
    ui_tokens::generate();
    catalog();
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let tex_dir = manifest.join("../../data/materials/textures");
    let mat_toml = manifest.join("../../data/materials/materials.toml");
    println!("cargo:rerun-if-changed={}", tex_dir.display());
    println!("cargo:rerun-if-changed={}", mat_toml.display());

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let target_rs = out_dir.join("embedded_textures.rs");

    if std::env::var("CARGO_FEATURE_GPU").is_err() {
        std::fs::write(
            target_rs,
            "pub const EMBEDDED: &[(&str, &[u8])] = &[];\npub const RAW_PNG_BYTES: usize = 0;\npub const PACKED_BYTES: usize = 0;\n",
        )
        .unwrap();
        return;
    }

    let (default_size, size_overrides) = load_target_sizes(&mat_toml);
    let mut color_files: Vec<String> = std::fs::read_dir(&tex_dir)
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| n.ends_with(".color.png"))
                .collect()
        })
        .unwrap_or_default();
    color_files.sort();

    let packed_dir = out_dir.join("packed_textures");
    std::fs::create_dir_all(&packed_dir).unwrap();

    let mut raw_png_bytes = 0usize;
    let mut packed_bytes = 0usize;
    let mut out = String::from("pub const EMBEDDED: &[(&str, &[u8])] = &[\n");

    for cf in &color_files {
        let name = cf.strip_suffix(".color.png").unwrap();
        let cpath = tex_dir.join(cf);
        let cbytes = std::fs::read(&cpath).unwrap();
        raw_png_bytes += cbytes.len();
        let (cw, ch, cch, cdata) = decode_png(&cbytes);

        let target = size_overrides
            .get(name)
            .copied()
            .unwrap_or(default_size)
            .min(cw.max(ch))
            .min(MAX_SIZE);
        let target = ((target / 4).max(1)) * 4;

        // Extract RGB + optional alpha from color.png (supports 1ch L, 2ch LA, 3ch RGB, 4ch RGBA).
        let mut rgb = Vec::with_capacity((cw * ch) as usize * 3);
        let mut color_alpha = Vec::new();
        match cch {
            1 => {
                for &l in &cdata {
                    rgb.extend_from_slice(&[l, l, l]);
                }
            }
            2 => {
                color_alpha.reserve((cw * ch) as usize);
                for px in cdata.as_chunks::<2>().0 {
                    rgb.extend_from_slice(&[px[0], px[0], px[0]]);
                    color_alpha.push(px[1]);
                }
            }
            3 => rgb = cdata,
            4 => {
                color_alpha.reserve((cw * ch) as usize);
                for px in cdata.as_chunks::<4>().0 {
                    rgb.extend_from_slice(&px[..3]);
                    color_alpha.push(px[3]);
                }
            }
            other => panic!("{cf}: unsupported channel count {other}"),
        }
        let rgb = resize_channels(&rgb, cw, ch, target, target, 3, true);
        let is_gray = rgb
            .as_chunks::<3>()
            .0
            .iter()
            .all(|p| p[0] == p[1] && p[1] == p[2]);

        let rpath = tex_dir.join(format!("{name}.roughness.png"));
        let rough_plane = if rpath.exists() {
            let rbytes = std::fs::read(&rpath).unwrap();
            raw_png_bytes += rbytes.len();
            let (rw, rh, rch, rdata) = decode_png(&rbytes);
            let single: Vec<u8> = rdata.chunks_exact(rch).map(|p| p[0]).collect();
            Some(resize_channels(&single, rw, rh, target, target, 1, false))
        } else if !color_alpha.is_empty() {
            Some(resize_channels(
                &color_alpha,
                cw,
                ch,
                target,
                target,
                1,
                false,
            ))
        } else {
            None
        };

        let npath = tex_dir.join(format!("{name}.normal.png"));
        let normal_rg = if npath.exists() {
            let nbytes = std::fs::read(&npath).unwrap();
            raw_png_bytes += nbytes.len();
            let (nw, nh, nch, ndata) = decode_png(&nbytes);
            let mut rg = Vec::with_capacity((nw * nh) as usize * 2);
            match nch {
                1 => {
                    for &l in &ndata {
                        rg.extend_from_slice(&[l, 128]);
                    }
                }
                2..=4 => {
                    for px in ndata.chunks_exact(nch) {
                        rg.extend_from_slice(&[px[0], px[1]]);
                    }
                }
                other => panic!("{name}.normal.png: unsupported channel count {other}"),
            }
            Some(resize_channels(&rg, nw, nh, target, target, 2, false))
        } else {
            None
        };

        let mut flags = 0u8;
        if !is_gray {
            flags |= 1;
        }
        if rough_plane.is_some() {
            flags |= 2;
        }
        if normal_rg.is_some() {
            flags |= 4;
        }

        let mut raw_payload = Vec::new();
        if is_gray {
            let gray: Vec<u8> = rgb.as_chunks::<3>().0.iter().map(|p| p[0]).collect();
            raw_payload.extend_from_slice(&encode_bc4_plane(&gray, target, target));
        } else {
            raw_payload.extend_from_slice(&rgb);
        }
        if let Some(rp) = &rough_plane {
            raw_payload.extend_from_slice(&encode_bc4_plane(rp, target, target));
        }
        if let Some(nrg) = &normal_rg {
            let nx: Vec<u8> = nrg.as_chunks::<2>().0.iter().map(|p| p[0]).collect();
            let ny: Vec<u8> = nrg.as_chunks::<2>().0.iter().map(|p| p[1]).collect();
            raw_payload.extend_from_slice(&encode_bc4_plane(&nx, target, target));
            raw_payload.extend_from_slice(&encode_bc4_plane(&ny, target, target));
        }

        let mut enc = DeflateEncoder::new(Vec::new(), Compression::new(6));
        enc.write_all(&raw_payload).unwrap();
        let deflated = enc.finish().unwrap();

        let mut blob = Vec::with_capacity(12 + deflated.len());
        blob.extend_from_slice(b"SNTX");
        blob.extend_from_slice(&(target as u16).to_le_bytes());
        blob.extend_from_slice(&(target as u16).to_le_bytes());
        blob.push(flags);
        blob.extend_from_slice(&[0, 0, 0]);
        blob.extend_from_slice(&deflated);

        packed_bytes += blob.len();
        let out_path = packed_dir.join(format!("{name}.sntx"));
        std::fs::write(&out_path, &blob).unwrap();
        let canon = out_path.canonicalize().unwrap();
        writeln!(
            out,
            "    ({name:?}, include_bytes!({:?})),",
            canon.to_string_lossy()
        )
        .unwrap();
    }
    out.push_str("];\n");
    writeln!(out, "pub const RAW_PNG_BYTES: usize = {raw_png_bytes};").unwrap();
    writeln!(out, "pub const PACKED_BYTES: usize = {packed_bytes};").unwrap();
    std::fs::write(target_rs, out).unwrap();
}

fn catalog() {
    let mut files = Vec::new();
    for folder in ["../../data/materials/textures", "../../data/assets"] {
        println!("cargo:rerun-if-changed={folder}");
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            let ext = path
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or_default();
            if !matches!(ext, "png" | "obj" | "wav") {
                continue;
            }
            let id = if folder.ends_with("textures") {
                format!("builtin://materials/{name}")
            } else if ext == "png" {
                format!("builtin://sky/{}", name.trim_end_matches(".png"))
            } else {
                format!("builtin://samples/{name}")
            };
            files.push(format!(
                "({id:?},{name:?},include_bytes!({:?}) as &[u8])",
                path.canonicalize().unwrap()
            ));
        }
    }
    files.sort();
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("catalog.rs"),
        format!("&[{}]", files.join(",")),
    )
    .unwrap();
}
