# Play lifecycle

rustudio v0.10.4 (`play.rs`, `mech.rs`) allows manual LoadCharacter with automatic loading off, waits five seconds by default after death, and estimates the fallback spawn centre at Y=10. Sentez runs its own embedded `data/gameplay` modules. The local player joins after server script registration; an enabled matching RespawnLocation wins over the first eligible spawn. A delayed reload checks character identity before replacing it.

## Rig

The reference keeps custom StarterCharacter motors and copies starter scripts at two distinct lifetimes. We clone player scripts once per join and character scripts per load. `avatar.luau` defines an original segmented teal and amber block rig with 15 visible parts, invisible root and no remote appearance requests. No animation tracks are loaded.

## Humanoid

`mech.rs` records WalkSpeed 16, JumpHeight 7.2, JumpPower take-off factor 1.06 and estimated step height 1.1. The embedded state machine emits old/new states, honours disabled states and makes Dead terminal per spawn. Direct health changes bypass shields; TakeDamage respects them.

Movement uses kinematic model pivots with anchored rig parts, a filtered Rapier floor ray and swept torso box, not full dynamic joint response. Tests exercise falling, walking, a one-stud step, slope limits, disabling jumps, seating, JumpHeight and MoveTo. Swimming and climbing are explicit states, not automatic terrain or ladder detection.

## Camera

The reference `runtime_ext.rs` projection tests distinguish full viewport and inset screen coordinates. Sentez currently has zero game GUI inset. The spring uses exponential time decay. Scriptable and Fixed preserve the assigned frame; Follow aligns behind its subject and Orbital bounds elevation. A filtered ray shortens the boom against collidable geometry.

## Input

Reference input probes enumerate held keys as input objects. Sentez tracks pressed keys, releases on blur and evaluates context bindings by descending priority then newest first. Input records are Luau tables. Studio text focus blocks viewport dispatch. Mouse queries exclude the local character; prompts currently support immediate interaction on a nearby part.

## Controls

The reference starts its player modules at join. Sentez supplies its own low-priority context action from `controls.luau`: camera-relative WASD, Space to jump and Shift for precise half-speed movement. Supply a `ControlScript`, `PlayerScriptsLoader` or `PlayerModule` in StarterPlayerScripts to replace the built-in mapping.

## Evidence

Like the reference player lifecycle tests, the headless tests advance simulated time rather than sleeping. `cargo test -p sentez-runtime --test character` checks Baseplate launch, W, Space, camera focus, wall collision, lava death and a new character at checkpoint Z=-17. In `examples/obby/game.snplace` walk forward to the gold platform and jump over red to green. `shots/m4-obby.png` is the CPU Studio capture at one second. Separately all nine required GPU render tests passed with Mesa lavapipe (one test thread).

## Studio

Reference property layout filters Hidden, Deprecated, NotBrowsable and read permissions above plugin level. We retain read security from the dump; scriptability alone does not determine panel visibility. The independent raw dump test checks inherited names and types across eleven gameplay classes and explicit Explorer icon coverage. Parent and Source follow Sentez's panel exclusions.

## Inspecting and replacing defaults

Rustudio v0.10.4 default_scripts.rs keeps a place's own character scripts and fills gaps on spawn. Sentez embeds original sources only. New templates persist StarterPlayerScripts/PlayerModule (controls + camera), six service modules, and StarterCharacterScripts/Animate. Animate exposes LocomotionState, not animation tracks. Edit Source normally. The last same-named child wins. Play fills missing starters in the temporary snapshot and clones them into PlayerScripts or the character. Stop discards that snapshot. Right-click either starter container → Insert Default Player Scripts to persist missing entries without replacing edits. PlayerModule is required once; an optional start function binds input and camera. Service modules receive engine and methods at bootstrap; edit commands never run project bootstrap code.

Spawn clearance uses HipHeight plus half the root height; horizontal facing avoids inheriting a tilted pad's roll. Camera smoothing snaps over teleports longer than the boom. Stop restores pre-play tabs, history, selection and clipboard in addition to the scene.

Server Run uses no local player or render callbacks. Pause releases held client actions and blocks both input and simulation updates. StarterGui and StarterPack templates copy into PlayerGui and Backpack on character load. `tilted_pad_respawns_upright` exercises explicit RespawnLocation and vertical clearance. Interactive movement and mouse feel have not been verified on a physical desktop.

## Rotation regression (build 13)
Rustudio v0.10.4's play_server_character_tests drives a focused, joined player with keyboard transitions at 60 Hz. Here we drive the public input bridge in Baseplate, also varying frame duration. World position and heading must change; local limb offsets, sizes and unit axes must not.
