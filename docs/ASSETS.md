# Asset Manager

The v0.10.4 browser separates search, import and DOM usage discovery. This local implementation shares one catalog between the Output dock's Asset Manager tab and the … menu on editable Content and ContentId fields. No network or platform inventory is involved.

- `builtin://materials/` indexes the embedded material maps. `builtin://sky/` includes clouds, clear and two celestial defaults. The two sky background PNGs are previews; the GPU panorama uses the original cloud data. `builtin://samples/` holds an original pyramid OBJ and synthesized chime WAV. Copy creates a distinct project file.
- `project://` is relative to `assets/`. Refresh scans nested directories without traversing symlinks. Import checks PNG/JPEG decoding, WAV container signatures and simple OBJ vertices and positive face indices. It never overwrites another file. Importing a mesh or audio resource does not itself provide a mesh renderer or audio player.
- Select an image for a thumbnail. Find uses selects referencing instances. Rename updates matching content properties in the open scene; save the scene after renaming. Filesystem operations are not covered by scene undo. Deleting an in-use file is blocked. Missing sky images use analytic shading. References survive serialization even when the file is missing.

Verification: `asset_round_trip` checks invalid bytes and path traversal, duplicate import prevention, binding to a Sky face, scene save/reload, usage discovery and a missing image. Desktop file selection and non-image previews are not covered by this test.

Rustudio v0.10.4 asset_manager/ui.rs separates scope, search, grid/list and details. Here the roots are built-in and project, not online accounts. Browse nested path prefixes, resize previews and drag an ID to an editable Content field. Right-click Rename focuses the inspector; Delete requires confirmation; Find Usages refreshes the selection and paths. Import validates PNG/JPEG, WAV or OBJ before creating a file. `--assets --screenshot path` isolates the real panel.

### Browser staging
v0.10.4 requests asynchronous previews from a service. Studio stays offline: a bounded local worker reads visible project or built-in images, decodes and downsizes them, and requests repaint. The UI registers completed textures; project refresh drops both queues. Selection size uses metadata. The deterministic screenshot harness alone decodes synchronously. Limits and queue capacity: `data/theme/assets.toml`.
