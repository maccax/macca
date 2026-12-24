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
GetEventGroupPointsInRadiusByMask(center: vector3, radius: number, groupKey: integer, mask: uint32, expected: uint32, filter: integer): (boolean, table)
```

## Parameters

- `center` (vector3): Search center.
- `radius` (number): Nonnegative search radius.
- `groupKey` (integer): Key of the group to search.
- `mask` (uint32): Mask of attributes to compare.
- `expected` (uint32): Expected masked value.
- `filter` (integer): Additional selection criterion.

## Returns

- `any` (boolean): True when the list is not empty.
- `points` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local any, points = GetEventGroupPointsInRadiusByMask(GetEntityCoords(PlayerPedId()), 50.0, groupKey, 0, 0, 0)
if any then for _, p in ipairs(points) do print(p[1], p[2]) end end
```
