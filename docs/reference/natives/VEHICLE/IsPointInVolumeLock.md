---
name: IsPointInVolumeLock
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsPointInVolumeLock

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Checks if a sphere of radius 0.01 overlaps a volume lock that matches the filters.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsPointInVolumeLock(position, useContext, matchCode, excludeCode)
```
