---
name: SetPedMaxMoveBlendRatio
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedMaxMoveBlendRatio

Sets the ped's maximum movement blend ratio and updates movement.

```lua
SetPedMaxMoveBlendRatio(ped: Ped, ratio: number): void
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `ratio` (number): Maximum movement blend ratio, observed values range from 1.6 to 3.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMaxMoveBlendRatio(PlayerPedId(), 1.0)
```

See also: SetPedKeepTask
