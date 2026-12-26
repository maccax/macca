---
name: GetEventGroupPointsInRadius
kind: native
category: CAMERA
status: experimental
confidence: strong
---

# GetEventGroupPointsInRadius

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Lists eligible group points in range by increasing distance. Returns true if the array contains results.

```lua
GetEventGroupPointsInRadius(position: vector3, radius: number, groupKey: integer, includeSet: boolean, includeClear: boolean, filter: integer, results: int64): (boolean, int64)
```

## Parameters

- `position` (vector3): Point search center.
- `radius` (number): Exclusive distance limit.
- `groupKey` (integer): Group lookup key.
- `includeSet` (boolean): Allows entries with the first flag set when the two choices differ.
- `includeClear` (boolean): Allows entries with the first flag clear when the two choices differ.
- `filter` (integer): Additional selection criterion, zero observed.
- `results` (int64): Writable reference to the managed array of key and index pairs, reused or replaced.

## Returns

- `result` (boolean): Not described yet.
- `results` (int64): Not described yet.

## Notes

Experimental client call.

See also: GetCamCoord
