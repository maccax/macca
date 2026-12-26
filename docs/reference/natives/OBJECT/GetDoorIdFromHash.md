---
name: GetDoorIdFromHash
kind: native
category: OBJECT
status: stable
confidence: strong
---

# GetDoorIdFromHash

Resolves a door key to the ID used to check its state.

```lua
GetDoorIdFromHash(doorHash: Hash): int64
```

## Parameters

- `doorHash` (Hash): The door: [doors.md](../../doors.md) has the 3,570 of the map, each with its number here, what it opens and its place.

## Returns

64-bit property, or zero if the door record is absent.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Each door asked for keeps one of the 1,250 places of the game until the game closes: ask for the doors near the player, never for the whole list. Past 500 different doors, all resources together, Macca gives an error that says so.

## Example

```lua
-- is the door of the vault closed?
local door = GetDoorIdFromHash(0x0001776E)
if DoorSystemGetIsPhysicsLoaded(door) then print(IsDoorClosed(door)) end
```
