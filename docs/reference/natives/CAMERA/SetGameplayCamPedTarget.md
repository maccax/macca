---
name: SetGameplayCamPedTarget
kind: native
category: CAMERA
status: stable
confidence: strong
---

# SetGameplayCamPedTarget

Sets the gameplay camera mode and target ped. Mode zero clears the target.

```lua
SetGameplayCamPedTarget(mode: uint32, ped: Ped): void
```

## Parameters

- `mode` (uint32): Targeting mode, zero to clear.
- `ped` (Ped): Target ped or empty reference when clearing.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGameplayCamPedTarget(0, PlayerPedId())
```
