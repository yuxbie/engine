## Sky
[Poly Haven – Kloofendal 48d Partly Cloudy (Pure Sky)](https://polyhaven.com/a/kloofendal_48d_partly_cloudy_puresky), CC0. [2K HDR original](https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/2k/kloofendal_48d_partly_cloudy_puresky_2k.hdr) stored as `data/skies/day.hdr`. Derivative: `convert day.hdr -colorspace Gray -contrast-stretch 2%x2% -depth 8 gray:clouds.r8`.

Document formatting uses unmodified [StyLua 2.7](https://github.com/JohnnyMorganz/StyLua/tree/v2.7.0), MPL-2.0 ([source](https://crates.io/crates/stylua/2.7.0), [license](https://www.mozilla.org/MPL/2.0/)). glTF embeds buffers using base64 (MIT/Apache-2.0). Template thumbnails are original Sentez illustrations.

Lighting pass: no new third-party images, HDRIs or meshes. Sky reflection mip levels are derived locally from the existing embedded or project-provided sky images.
