//! Per-frame renderer statistics and GPU pass timing through timestamp queries.

use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

pub const PASS_SHADOW: usize = 0;
pub const PASS_SCENE: usize = 1;
pub const PASS_POST: usize = 2;
const PASSES: usize = 3;
const IDLE: u8 = 0;
const PENDING: u8 = 1;
const READY: u8 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PassMillis {
    pub shadow: f32,
    pub scene: f32,
    pub post: f32,
}

impl PassMillis {
    pub fn total(&self) -> f32 {
        self.shadow + self.scene + self.post
    }
}

#[derive(Clone, Debug, Default)]
pub struct FrameStats {
    pub instance_upload: bool,
    pub draw_calls: u32,
    pub instances: u32,
    pub triangles: u64,
    pub build_ms: f32,
    pub record_ms: f32,
    pub shadow_drawn: bool,
    /// True when the shadow map was reused from the previous frame.
    pub shadow_cached: bool,
    /// Frustum / small-part culling result for this frame.
    pub cull: crate::cull::CullStats,
    pub gpu: Option<PassMillis>,
}

pub struct GpuTimer {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    state: Arc<AtomicU8>,
    period_ns: f32,
    used: Cell<[bool; PASSES]>,
    last: Option<PassMillis>,
}

impl GpuTimer {
    /// `None` when the device was created without `TIMESTAMP_QUERY`.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Option<Self> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let size = (PASSES * 2 * 8) as u64;
        Some(Self {
            set: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("pass-timestamps"),
                ty: wgpu::QueryType::Timestamp,
                count: (PASSES * 2) as u32,
            }),
            resolve: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("timestamp-resolve"),
                size,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            read: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("timestamp-read"),
                size,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            state: Arc::new(AtomicU8::new(IDLE)),
            period_ns: queue.get_timestamp_period(),
            used: Cell::new([false; PASSES]),
            last: None,
        })
    }

    pub fn last(&self) -> Option<PassMillis> {
        self.last
    }

    /// Collects a finished read-back; call once per frame before recording.
    pub fn poll(&mut self, device: &wgpu::Device) {
        device.poll(wgpu::Maintain::Poll);
        if self.state.load(Ordering::Acquire) != READY {
            return;
        }
        let used = self.used.get();
        let ms = {
            let data = self.read.slice(..).get_mapped_range();
            let ticks: &[u64] = bytemuck::cast_slice(&data);
            let span = |p: usize| {
                if !used[p] {
                    return 0.0;
                }
                let (a, b) = (ticks[p * 2], ticks[p * 2 + 1]);
                b.saturating_sub(a) as f32 * self.period_ns / 1.0e6
            };
            PassMillis {
                shadow: span(PASS_SHADOW),
                scene: span(PASS_SCENE),
                post: span(PASS_POST),
            }
        };
        self.read.unmap();
        self.last = Some(ms);
        self.state.store(IDLE, Ordering::Release);
    }

    /// False while a read-back is still in flight, so that frame cannot be timed.
    pub fn armed(&self) -> bool {
        self.state.load(Ordering::Acquire) == IDLE
    }

    pub fn writes(&self, pass: usize) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            query_set: &self.set,
            beginning_of_pass_write_index: Some((pass * 2) as u32),
            end_of_pass_write_index: Some((pass * 2 + 1) as u32),
        }
    }

    pub fn resolve(&self, enc: &mut wgpu::CommandEncoder, used: [bool; PASSES]) {
        self.used.set(used);
        enc.resolve_query_set(&self.set, 0..(PASSES * 2) as u32, &self.resolve, 0);
        enc.copy_buffer_to_buffer(&self.resolve, 0, &self.read, 0, (PASSES * 2 * 8) as u64);
    }

    /// Starts the asynchronous read-back; call right after `queue.submit`.
    pub fn after_submit(&self) {
        self.state.store(PENDING, Ordering::Release);
        let state = self.state.clone();
        self.read
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                state.store(if result.is_ok() { READY } else { IDLE }, Ordering::Release);
            });
    }
}
