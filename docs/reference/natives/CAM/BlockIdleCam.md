---
name: BlockIdleCam
kind: native
category: CAM
status: stable
confidence: strong
---

# BlockIdleCam

Blocks the game's idle camera: the cinematic camera, with black bars, that starts when the player stays still.

```lua
BlockIdleCam(blocked: boolean): void
```

## Parameters

- `blocked` (boolean): true keeps the game's idle camera from starting; false lets it start again.

## Returns

No return value.

## Notes

Client only. Call it again after the player respawns: a respawn clears it.

## Example

```lua
-- While a menu is open.
BlockIdleCam(true)
ForceIdleCamOff(false, false)
-- When it closes.
BlockIdleCam(false)
```

See also: ForceIdleCamOff, ReleaseIdleCamForce
