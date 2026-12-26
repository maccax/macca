---
name: GetEntitiesInVolumeById
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetEntitiesInVolumeById

Adds matching entities inside the specified volume to an item set and returns the count.

```lua
GetEntitiesInVolumeById(volumeId: integer, itemSet: integer, matchClass: integer): integer
```

## Parameters

- `volumeId` (integer): Valid volume ID.
- `itemSet` (integer): Writable item set receiving the entities.
- `matchClass` (integer): Class to match, 2 used for vehicles.

## Returns

The number of matching entities added to the item set from the volume.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntitiesInVolumeById(0, 0, 0))
```
