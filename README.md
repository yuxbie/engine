# Sentez Engine

An open game engine and editor with **Roblox Studio's workflow and Roblox's Luau API**, written in
Rust + egui, with **no dependency on Roblox** (no servers, no accounts, no CDN, no client).
Games export as a single standalone executable you can ship on Steam, itch.io or anywhere else.

```sh
cargo run --release -p sentez-studio            # the editor
cargo run -p sentez-cli -- run examples/hello-world/game.snplace 3   # run a game headless
cargo run -p sentez-cli -- parity               # how much of the Roblox API exists
scripts/shots.sh                            # headless editor screenshots in shots/
cargo build --release -p sentez-player          # the executable that ships with your game
```

Start with **[docs/PLAN.md](docs/PLAN.md)** (plan + analysis of the reference projects),
**[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** and **[AGENTS.md](AGENTS.md)** (for AI agents).
Status: see **[docs/ROADMAP.md](docs/ROADMAP.md)** — M0 is done, the rest is planned and honest.
