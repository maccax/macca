---
name: IsDoorFullyOpenWithinTolerance
kind: native
category: DOOR_SYSTEM
status: stable
confidence: verified
---

# IsDoorFullyOpenWithinTolerance

Checks whether absolute door travel reaches at least one minus the tolerance.

```lua
IsDoorFullyOpenWithinTolerance(doorId: int64, tolerance: number): boolean
```

## Parameters

- `doorId` (int64): Identifies the door being tested.
- `tolerance` (number): Dimensionless margin subtracted from 1. Which values are valid is not known yet.

## Returns

True when the absolute travel is at least 1 minus tolerance. A missing door returns false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- doorHash: the key of a door of the game.
local door = GetDoorIdFromHash(doorHash)
print(IsDoorFullyOpenWithinTolerance(door, 1.0))
```
