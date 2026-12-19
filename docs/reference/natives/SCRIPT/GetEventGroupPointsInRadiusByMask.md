---
name: GetEventGroupPointsInRadiusByMask
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# GetEventGroupPointsInRadiusByMask

Collects nearby group points in distance order after filtering attributes. Returns true for a nonempty list.

```lua
GetEventGroupPointsInRadiusByMask(center: vector3, radius: number, groupKey: integer, mask: uint32, expected: uint32, filter: integer, points: int64): (boolean, int64)
```

## Parameters

- `center` (vector3): Search center.
- `radius` (number): Nonnegative search radius.
- `groupKey` (integer): Key of the group to search.
- `mask` (uint32): Mask of attributes to compare.
- `expected` (uint32): Expected masked value.
- `filter` (integer): Additional selection criterion.
- `points` (int64): Reference to a managed array of key and index pairs, reused or replaced.

## Returns

- `result` (boolean): result
- `points` (int64): points

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, points = GetEventGroupPointsInRadiusByMask(GetEntityCoords(PlayerPedId()), 1.0, 0, 0, 0, 0, 0)
print(result, points)
```
