---
name: GetEntitiesNearPoint
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntitiesNearPoint

Adds entities inside a sphere to the supplied item set.

```lua
GetEntitiesNearPoint(position: vector3, radius: number, itemSet: integer, entityClass: integer): integer
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres. Observed values (4, 10, 1.0, 3, 50, 20, 40, 8, 150, 0.5).
- `itemSet` (integer): Destination item-set handle created by the caller. The query appends matches.
- `entityClass` (integer): Entity class filter. 1 selects peds and 2 vehicles. Code 3 selects a third class, probably objects, used in model-based lookups. Observed values (2, 1, 3).

## Returns

Number of matching entities added to the item set.

## Notes

Client only. The item set accepts at most 256 entries on this path.

See also: GetEntitiesInVolume, GetMatchingEntities
