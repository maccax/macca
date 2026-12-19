---
name: SetPedMaxMoveBlendRatio
kind: native
category: PED
status: experimental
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

Experimental client call.

See also: SetPedKeepTask
