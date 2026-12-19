use super::{path, L};
use egui::{ColorImage, Context, TextureHandle};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, SyncSender},
};

type Request = (String, Option<PathBuf>);
type Reply = (String, Option<ColorImage>);

pub(super) struct Worker {
    requests: SyncSender<Request>,
    pub replies: Receiver<Reply>,
}
impl Worker {
    pub fn new(ctx: Context) -> Self {
        let (requests, jobs) = mpsc::sync_channel::<Request>(L.queue_capacity);
        let (results, replies) = mpsc::sync_channel(L.queue_capacity);
        std::thread::spawn(move || {
            for (id, dir) in jobs {
                let image = decode(&id, dir.as_deref());
                if results.send((id, image)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Self { requests, replies }
    }
    pub fn submit(&self, id: &str, dir: Option<PathBuf>) -> bool {
        self.requests.try_send((id.to_owned(), dir)).is_ok()
    }
}

pub(super) fn decode(id: &str, dir: Option<&Path>) -> Option<ColorImage> {
    let owned;
    let data = if let Some(b) = sentez_render::BUILTINS.iter().find(|b| b.0 == id) {
        b.2
    } else {
        owned = std::fs::read(path(dir?, id)?).ok()?;
        &owned
    };
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(L.max_image_side);
    limits.max_image_height = Some(L.max_image_side);
    reader.limits(limits);
    let tex = reader
        .decode()
        .ok()?
        .thumbnail(L.max as u32, L.max as u32)
        .into_rgba8();
    Some(ColorImage::from_rgba_unmultiplied(
        [tex.width() as usize, tex.height() as usize],
        &tex,
    ))
}

pub(super) fn upload(ctx: &Context, id: &str, image: Option<ColorImage>) -> Option<TextureHandle> {
    image.map(|im| ctx.load_texture(id, im, Default::default()))
}

#[test]
fn worker_returns_a_bounded_preview() {
    let w = Worker::new(Context::default());
    let id = sentez_render::BUILTINS
        .iter()
        .find(|b| super::browser::kind(b.0) == 1)
        .unwrap()
        .0;
    assert!(w.submit(id, None));
    let (name, texture) = w
        .replies
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    assert_eq!(name, id);
    assert!(texture.unwrap().size.iter().all(|&s| s <= L.max as usize));
}
