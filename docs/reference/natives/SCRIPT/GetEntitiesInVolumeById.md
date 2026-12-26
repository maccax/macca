---
name: GetEntitiesInVolumeById
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetEntitiesInVolumeById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds matching entities inside the specified volume to an item set and returns the count.

```lua
GetEntitiesInVolumeById(volumeId: integer, itemSet: integer, matchClass: integer): integer
```

## Parameters

- `volumeId` (integer): Valid volume ID.
- `itemSet` (integer): Writable item set receiving the entities.
- `matchClass` (integer): Class to match, 2 used for vehicles.

## Returns

Adds matching entities inside the specified volume to an item set and returns the count.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: valid volume ID
-- itemSet: writable item set receiving the entities
-- matchClass: class to match, 2 used for vehicles
print(GetEntitiesInVolumeById(volumeId, itemSet, matchClass))
```
