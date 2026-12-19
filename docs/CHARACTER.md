# Play lifecycle

rustudio v0.10.4 (`play.rs`, `mech.rs`) allows manual LoadCharacter with automatic loading off, waits five seconds by default after death, and estimates the fallback spawn centre at Y=10. Sentez runs its own embedded `data/gameplay` modules. The local player joins after server script registration; an enabled matching RespawnLocation wins over the first eligible spawn. A delayed reload checks character identity before replacing it.
