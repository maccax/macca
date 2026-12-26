---
name: FindClosestEventGroupEntryByMask
kind: native
category: OBJECT
status: stable
confidence: strong
---

# FindClosestEventGroupEntryByMask

Returns the closest group entry key within the radius after filtering masked attributes, or zero if none matches.

```lua
FindClosestEventGroupEntryByMask(position: vector3, radius: number, groupKey: integer, mask: uint32, expected: uint32): uint32
```

## Parameters

- `position` (vector3): Search center.
- `radius` (number): Exclusive distance limit.
- `groupKey` (integer): Group lookup key, falling back to a global search if no group has it.
- `mask` (uint32): Mask of attributes to compare.
- `expected` (uint32): Value expected after masking.

## Returns

Unsigned integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(FindClosestEventGroupEntryByMask(GetEntityCoords(PlayerPedId()), 1.0, 0, 0, 0))
```
