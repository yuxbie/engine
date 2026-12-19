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

## Build 14 native repeat (not the offscreen table)

Reference v0.10.4 native loop distinguishes Mailbox and compositor-paced redraws. Sentez uses AutoVsync/AutoNoVsync, not a forced Mailbox; no evidence here for changing the user's sync choice. Run `SENTEZ_WINDOW_BENCH=1 xvfb-run -a -s '-screen 0 1680x1050x24' target/debug/sentez-studio` (dev debug=0). A native eframe window, default layout, 1200 grid objects plus floor, scripted yaw, five warm-ups, 32 update intervals, Vulkan llvmpipe LLVM 15.0.6. Interval includes compositor and waits, not a separate present timestamp or physical input latency. UI includes submission, GPU timestamps lag and overlap. F7 graph uses viewport.toml budget; idle gaps >=250 ms are excluded from the overlay, **not** from the probe.

|run, ms|mean|p95|median UI|build|record|shadow|scene|post|
|---|---:|---:|---:|---:|---:|---:|---:|---:|
|baseline + probe|974.663|9706.949|1.431|.583|.235|20.376|117.016|23.002|
|baseline repeat|957.927|9778.001|1.370|.552|.234|19.317|103.968|22.092|
|motion scaling + transfer fixes|122.319|140.687|1.329|.534|.232|19.935|67.926|6.001|
|also apply Low values|99.917|108.932|1.324|.530|.231|15.399|53.178|6.182|

Not equal quality: motion now uses draft scale 0.5 then restores once, rather than interpolating through many target allocations. Previously all pointer drags counted, keyboard movement did not. Auto software selected Low by name but kept High values. Low now skips redundant PCF taps. Tail stalls reproduced twice; precise driver stall cause not isolated. This is not hardware performance, and **does not reach 16.67 ms**.

Native uses registered wgpu output, not CPU texture upload. SceneCache uses revision and epoch; camera sync writes are untracked. Frustum culling and shape instancing with material indices already existed. Instance uploads now skip identical prefixes; CPU batch vectors still allocate. Shortcut lookup shares an Arc. Click/drag picking is event-based. No physics tick in edit. `studio_profile` separately measured Explorer 0.0716 ms, Properties 0.1311 ms, Play tick 23.5254 ms. Output, picking, present and queue wait not isolated. Release defaults opt 3/unwind, thin LTO, one codegen unit; dev opt 1 including egui/image/wgpu, opt 2 for Rapier/wgpu-core and hot local crates.

### Camera input
Reference v0.10.4 viewport: wheel toward the pointer ray, middle drag pan, normalized dt fly, preference-driven sensitivity. Studio sums winit MouseMotion through egui's pointer.motion, without multiplying pixel counts by dt. Analytic first-order integration for constant target velocity; long stalls discard time beyond max_step. Shift + secondary pans. F frames selected part/model bounds. The window probe drives camera pose before UI, not a HID event: input-to-photon latency is unmeasured.

### Renderer follow-up
The combined depth-effects shader initially regressed software Auto to 326.321 / 356.331 ms (mean / p95), with post >210 ms even when effects were disabled. Separate fast fragment entry reduced post to ~1.4 ms. Paired native workload with GlobalShadows explicitly enabled after property wiring: **98.616 / 114.467 ms**, same 32-frame method. This does not measure High/Ultra or native hardware.

### Final native repeat
After retaining visibility, bounds, selected offsets and instance staging vectors and moving thumbnail decode off the UI thread, 32 synthetic motion frames measured **96.059 ms mean / 108.723 ms p95** (Xvfb, llvmpipe, software Auto, draft motion). Per-pass median ms: {'ui': 1.415, 'build': 0.537, 'record': 0.26, 'shadow': 15.283, 'scene': 53.103, 'post': 1.363}. This is a single run, not a claim of zero allocations in egui or the driver. Same-capacity instance storage reuse is covered by a regression test.
