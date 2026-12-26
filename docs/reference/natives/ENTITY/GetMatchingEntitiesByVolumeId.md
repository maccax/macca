---
name: GetMatchingEntitiesByVolumeId
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetMatchingEntitiesByVolumeId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds matching entities to an item set and returns the number added. The options control whether to use the volume ID.

```lua
GetMatchingEntitiesByVolumeId(volumeId: integer, itemSet: integer, matchClass: integer, matchFlags: uint32, matchModel: int64, decorFilter: int64): integer
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `itemSet` (integer): Existing item set with room for entities.
- `matchClass` (integer): Class selection. Values 1, 2 and 3 select distinct filters. Zero cancels the search.
- `matchFlags` (uint32): Mask 1 checks the volume and mask 2 applies an additional state filter. They can be combined.
- `matchModel` (int64): Model key compared across eight bytes. Zero skips this filter.
- `decorFilter` (int64): Managed text reference for the required property name. A null reference or empty text skips this check.

## Returns

Adds matching entities to an item set and returns the number added. The options control whether to use the volume ID.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetMatchingEntitiesByVolumeId(volumeId, itemSet, matchClass, matchFlags, matchModel, decorFilter)
```
