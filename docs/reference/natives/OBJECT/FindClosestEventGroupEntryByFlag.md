---
name: FindClosestEventGroupEntryByFlag
kind: native
category: OBJECT
status: stable
confidence: strong
---

# FindClosestEventGroupEntryByFlag

Finds the nearest group entry within range matching the selected state. Returns its key or zero.

```lua
FindClosestEventGroupEntryByFlag(position: vector3, radius: number, groupKey: integer, requiredState: boolean): uint32
```

## Parameters

- `position` (vector3): Search center.
- `radius` (number): Exclusive distance limit.
- `groupKey` (integer): Group lookup key.
- `requiredState` (boolean): Required state of the first entry flag.

## Returns

Unsigned integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(FindClosestEventGroupEntryByFlag(GetEntityCoords(PlayerPedId()), 1.0, 0, true))
```
