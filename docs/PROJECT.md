# Local projects

The native window starts at Home unless a path was supplied. Screenshot and benchmark fixtures use explicit editor sessions. Like v0.10.4 `start_page.rs`, Close returns to a list of local history and templates. Unlike its cloud and sync workflows, Sentez works offline.

Choose a parent directory, a new single-component name, and a bundled template. Creation never adopts an existing directory. A version 1 folder contains:

- `project.sentez`: JSON object, numeric `version` 1 and nonempty `name`.
- `game.snplace`: authoritative scene including script sources.
- `assets/` and `scripts/`: project files; scripts here do not implicitly execute.
- `.sentez/`: private metadata directory, not copied by Save As.

Open Project selects the folder. The manifest, place and required directories must exist before replacing the editor session. Save writes the current place. Project Save As creates a new folder, copies local assets and scripts without following links, and writes the current model. Home can also open legacy `.snplace` files directly. Recent paths are deduplicated in `recent.json` under Studio's user configuration directory (15 most recent first). A stale entry produces an error instead of creating an empty project.

For legacy conversion choose File → Save as Project Folder. Open from File and Open Project pass through the same dirty-state guard. Tests cover conflicts, missing and malformed manifests, invalid names, deduplicated history, template instantiation and returning to Home. OS folder dialogs require desktop verification.
