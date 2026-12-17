# Reference tracking (rustudio)

The reference project is <https://github.com/rustudio-org/rustudio>. We do not copy its code
(GPL-3.0): we read its behaviour, its data tables and its measurements, then write our own code.
Numeric constants and colour values are facts, not code — those may be taken.

Roblox's own behaviour is the higher authority: where the reference is wrong, Sentez follows Roblox.

## Pin

| Field | Value |
|---|---|
| Reference version tag | **v0.10.4** |
| Reference commit | **`a57bc23aa2986722035f63904c1fd911c470c554`** (the commit `v0.10.4` points at; release published 2026-12-10T02:57Z) |
| Reference `main` at the same moment | `a57bc23aa2986722035f63904c1fd911c470c554` (tag commit; prior hash `3a245105` was replaced in upstream history recovery) |
| Scanned on | 2026-12-10 |
| `docs/GAPS.md` baseline | latest scan is the pin above; the earlier `GAPS.md` survey did **not** record a reference commit, so which commit it was based on is **indeterminate** (it is known to predate v0.8.2) |
| Workspace checkout | full clone at `../ref/rustudio` (never shallow), `git pull` before every session |

Earlier releases for context: v0.10.0 (2026-12-06), v0.10.2 (2026-12-08), v0.10.3 (2026-12-09),
v0.10.4 (2026-12-10). The project ships several releases per week.

## Sync method

```sh
git -C ../ref/rustudio pull --ff-only          # or clone it once, fully, from the repository root
scripts/ref-diff.sh                             # commits since the pinned hash, grouped, Markdown
```

`scripts/ref-diff.sh` reads the pin from the table above, lists every commit between it and
`origin/main` (message, date, changed paths), groups them by area (ui / gizmo / properties /
explorer / script editor / render / physics / engine / other) and writes Markdown to stdout
(`OUT=file.md` writes it to a file). It exits non-zero when it cannot resolve the pin, so a broken
pin is noticed.

`.github/workflows/reference-watch.yml` runs the script weekly and on demand. If the reference
moved, it opens or updates a single open issue labelled `reference-sync`, with one section per
release tag (the commits between tags, summarised).

## Sync session (in this order)

1. `git -C ../ref/rustudio pull --ff-only` and `scripts/ref-diff.sh`.
2. Classify every commit: **feature** / **bug fix** / **Roblox-bound, skip** (account, cloud,
   Team Create, marketplace, mobile store, Roblox asset download — the skip list in `GAPS.md` §A).
3. Add what the engine side needs to `docs/GAPS.md`, with the commit that motivated it.
4. Implement, one item per commit, each with a test; `scripts/check.sh` green before the push.
5. Move the pin in the table above to the commit that was actually scanned, with its tag read from
   the API (`releases/tags`), never typed from the release notes.

## Out of scope (kept out of the engine on purpose)

Roblox account sign-in and avatar, Open/Save/Publish to Roblox, Team Create, Toolbox cloud
catalogue, plugin marketplace, Roblox-hosted AI assistant, `rbxassetid://` resolution, cloud MCP,
Roblox asset downloads, mobile platform bridges (Android/iOS/web shells). Sentez never contacts
Roblox at runtime; the same list is `docs/GAPS.md` §A.

## Development-time data refresh

`scripts/update-api-dump.sh` downloads Roblox's public API dump once, at development time, and
rewrites `data/api/api-dump.json` (classes, properties, enums — everything reflection serves).
It is not part of any build or runtime path: a built Sentez Engine exe contains the dump and needs
no network. Cadence: weekly, or when a parity item is blocked by a missing/renamed class member.
After a refresh run `scripts/check.sh`; `data/*.toml` reference tests fail loudly on a bad rename.

## Reference strengths used as input (no code copied)

`docs/ENGINE-GAPS.md` (measured gap telemetry over a fidelity corpus), `docs/MECHANICS.md`
(measured Roblox behaviour per feature), `docs/PROFILING.md` (frame budget practice),
`docs/UI-PARITY.md` (Studio side-by-side scans), `docs/STUDIO-PANELS.md` (panel inventory).
Their measurements save us the time of measuring the same behaviour again; their code and their
file layout are not used.
