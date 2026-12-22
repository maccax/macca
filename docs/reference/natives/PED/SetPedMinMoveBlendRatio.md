---
name: SetPedMinMoveBlendRatio
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMinMoveBlendRatio

Sets a minimum movement blend ratio for the ped.

```lua
SetPedMinMoveBlendRatio(ped: Ped, ratio: number): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `ratio` (number): Ped movement blend ratio.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMinMoveBlendRatio(PlayerPedId(), 1.0)
```
