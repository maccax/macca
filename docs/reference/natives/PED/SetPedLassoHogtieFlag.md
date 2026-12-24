---
name: SetPedLassoHogtieFlag
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedLassoHogtieFlag

Changes a lasso restraint flag on the ped.

```lua
SetPedLassoHogtieFlag(ped: Ped, flagIndex: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `flagIndex` (uint32): Index of a lasso restraint bit. A valid index range has not been established for this flag bank.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. flagIndex goes from 0 to 31. Beyond that, nothing happens. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetPedLassoHogtieFlag(PlayerPedId(), 0, true)
```

See also: DoesEntityExist, IsEntityAPed
