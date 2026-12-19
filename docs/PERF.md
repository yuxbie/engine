# 1,200-part Studio profile

Reference Explorer caches its flattened visible order. At 038dfb2 Sentez cached the walk but cloned all rows and rebuilt selection order each frame. Reuse both vectors while the revision, project epoch, filter and expansion set match. Properties now retains its merged groups by selection, project epoch and revision; category filtering uses an iterator rather than a new vector. These are structural allocation reductions, not a heap trace.

Linux sandbox, Rust 1.100.1 optimized development profile with debug symbols off. Run `cargo test -p sentez-studio studio_profile -- --ignored --nocapture` and `cargo run -p sentez-studio -- bench --sizes 1200 --frames 8`. Headless egui 350×650, one warm-up then 100 redraws; Play averages 60 simulation steps. Home time measures initialization, not a native window. Each column is one run, so do not attribute system or physics variance to panel caching.

| milliseconds | before | after |
|---|---:|---:|
| Home initialization |28.2239|38.5155|
| Explorer |0.0482|0.0492|
| Properties |0.1363|0.0885|
| Play startup |30.3450|14.0910|
| Play tick |14.6052|17.6770|

1280×720 Mesa llvmpipe (LLVM 15.0.6), blocking software rendering, 78 draws and 555576 triangles. Not interactive hardware performance.

| Parts | Extract | Idle update | Frame mean | Frame p95 | GPU | Draws | Instances | Triangles | Physics sync | Physics step |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1200 | 1.95 ms | 0.000 ms | 2928.91 ms | 11845.76 ms | 2925.89 ms | 78 | 1201 | 555576 | 9.51 ms | 2.04 ms |
| 1200 | 1.69 ms | 0.000 ms | 2881.09 ms | 11818.54 ms | 2879.48 ms | 78 | 1201 | 555576 | 5.22 ms | 1.31 ms |
Rows: before, after. GPU tail latency remained high; no claim of faster Play or startup.

Re-run after warming shader caches before comparing hardware. The profile is ignored in ordinary CI because wall-clock values are host-dependent.

## Native window, 1,200 blocks — software Vulkan only

`CARGO_PROFILE_DEV_DEBUG=0 cargo build -p sentez-studio` then `xvfb-run -a /usr/bin/python3 scripts/window-profile.py` (python3-xlib, libXtst, Mesa lavapipe/llvmpipe LLVM 15.0.6, Xvfb 1280×1024, Rust 1.100.1). The baseline is 85b0747, after camera and selection fixes. Same 40×30 grid, default camera, XTest relative motion while holding RMB. Not the headless scene above. This is a single run on each version; **not hardware GPU, monitor scan-out or physical input latency**.

| Observable, ms | Before mean | Before p95 | After mean | After p95 |
|---|---:|---:|---:|---:|
| Changed viewport frames | 77.40 | 93.17 | 58.56 | 64.15 |
| Isolated input to first changed pixels | 87.07 | 96.15 | 74.53 | 87.46 |

XGetImage samples an interior 100×80 patch every ~2 ms plus readback overhead. Frame gaps are between distinct pixel samples in eight seconds of continuous movement (first three intervals excluded; 99 before, 132 after). Input delays use 24 alternating isolated ±7-unit motions and a 350 ms pause after each response. Nearest-rank p95. No measured regression in these four statistics. UI compositing, scheduling and X server polling are included. Camera-only draft scale is 0.48 on software, 0.60 otherwise, trading temporary resolution for time. 260 ms idle restores full resolution, with at least 120 ms between switches. Off-screen panel drags cannot change the camera key. GPU uploads compare packed bytes after culling and transparent sorting, while selection uses a separate pass. Both renderers respect Lighting.GlobalShadows; the empty-model test starts false and Baseplate explicitly sets true.

Idle investigation: a title command triggered another repaint on every frame under Xvfb. Caching the sent title reduced Studio CPU ticks over a two-second stationary hello-world sample from 594 to 0. Active capture requests continuous redraw. X11 F9 on/off changed 44,451 then 0 bytes versus the reference crop. The graph shows application update intervals, not the external visible-frame measurements. Vsync uses AutoVsync (AutoNoVsync when disabled), requested queue latency one frame. Release opt-level 3, thin LTO; dev optimizes rapier3d, egui, egui-wgpu, image, wgpu and wgpu-core.

For repeat runs keep the display geometry, adapter, settings and build profile identical. The harness also reports per-process user + system CPU ticks during a two-second pause; this is separate from frame and latency sampling. No hardware or cross-platform timing was collected.
