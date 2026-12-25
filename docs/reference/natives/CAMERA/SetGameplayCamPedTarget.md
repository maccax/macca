---
name: SetGameplayCamPedTarget
kind: native
category: CAMERA
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- mode: targeting mode, zero to clear
SetGameplayCamPedTarget(mode, PlayerPedId())
```
