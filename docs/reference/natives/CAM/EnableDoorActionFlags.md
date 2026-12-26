---
name: EnableDoorActionFlags
kind: native
category: CAM
status: stable
confidence: verified
---

# EnableDoorActionFlags

Enables selected door actions in one mask.

```lua
EnableDoorActionFlags(doorId: int64, flags: int64): void
```

## Parameters

- `doorId` (int64): Full 64-bit door ID.
- `flags` (int64): Combination of supported flags in the low 37 bits.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own. Take the number from GetDoorIdFromHash: another one keeps one of the 1,250 places of the game until the game closes, and counts among the 500 doors that scripts can ask for.

## Example

```lua
-- doorHash: the key of a door of the game.
local door = GetDoorIdFromHash(doorHash)
EnableDoorActionFlags(door, 0)
```
