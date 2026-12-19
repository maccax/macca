---
name: FindClosestEventGroupEntry
kind: native
category: OBJECT
status: stable
confidence: strong
---

# FindClosestEventGroupEntry

Returns the closest group entry key within the radius, or zero if no point qualifies.

```lua
FindClosestEventGroupEntry(position: vector3, radius: number, groupKey: integer): uint32
```

## Parameters

- `position` (vector3): Search center.
- `radius` (number): Exclusive distance limit.
- `groupKey` (integer): Group lookup key with a global fallback.

## Returns

Unsigned integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(FindClosestEventGroupEntry(GetEntityCoords(PlayerPedId()), 1.0, 0))
```
