---
name: IsPointInVolumeLock
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsPointInVolumeLock

Checks if a sphere of radius 0.01 overlaps a volume lock that matches the filters.

```lua
IsPointInVolumeLock(position: vector3, useContext: boolean, matchCode: integer, excludeCode: integer): boolean
```

## Parameters

- `position` (vector3): World position.
- `useContext` (boolean): True includes the current context in the filter.
- `matchCode` (integer): Code to look for in the lock categories, or zero to skip this filter.
- `excludeCode` (integer): If the first code is zero, looks for a category different from this nonzero code.

## Returns

True if a sphere of radius 0.01 at the point overlaps a volume lock matching the filters.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPointInVolumeLock(GetEntityCoords(PlayerPedId()), true, 0, 0))
```
