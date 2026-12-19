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
