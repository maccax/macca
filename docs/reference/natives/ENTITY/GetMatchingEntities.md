---
name: GetMatchingEntities
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# GetMatchingEntities

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Collects entities matching a volume and additional filters.

```lua
GetMatchingEntities(volume: integer, itemSet: integer, entityClass: integer, queryMode: integer, modelId: int64, filterData: in<QueryFilter>): integer
```

## Parameters

- `volume` (integer): Handle of the search volume, created before the query.
- `itemSet` (integer): Destination item-set handle created by the caller. The query appends matches.
- `entityClass` (integer): Entity class filter. 1 selects peds and 2 vehicles. Code 3 selects a third class, probably objects, used in model-based lookups.
- `queryMode` (integer): Additional integer selection mode. The accepted list is not confirmed yet.
- `modelId` (int64): 64-bit model identifier.
- `filterData` (in<QueryFilter>): Address of a structured query filter with fields beyond byte 40. Its full layout is unknown.

## Returns

Number of matching entities reported by the query.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- GetMatchingEntities requires a structured native input.
```

See also: GetEntitiesNearPoint, GetEntitiesInVolume
