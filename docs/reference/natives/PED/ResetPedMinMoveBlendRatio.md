---
name: ResetPedMinMoveBlendRatio
kind: native
category: PED
status: stable
confidence: strong
---

# ResetPedMinMoveBlendRatio

Clears the minimum movement blend ratio override for the ped.

```lua
ResetPedMinMoveBlendRatio(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPedMinMoveBlendRatio(PlayerPedId())
```
