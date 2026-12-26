---
name: NetworkResurrectLocalPlayer
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkResurrectLocalPlayer

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a resurrection request for the local player and submits it locally, including in single-player.

```lua
NetworkResurrectLocalPlayer(position: vector3, heading: number, spawnOption: integer, relativeEntity: Entity, spawnFlag: boolean = true): void
```

## Parameters

- `position` (vector3): World-space position, in x, y, z order, in world units.
- `heading` (number): World heading in radians.
- `spawnOption` (integer): Respawn option. The local request tests whether it is positive. Its gameplay effect is not confirmed yet.
- `relativeEntity` (Entity): Optional reference carried in the resurrection request. Its role relative to the spawn position needs confirmation.
- `spawnFlag` (boolean): True selects resurrection flags 0x49 and false selects 0x4D. The effect of the differing bit is not confirmed yet.

## Returns

No return value.

See also: NetworkResurrectLocalPlayer2
