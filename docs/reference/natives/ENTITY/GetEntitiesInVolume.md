---
name: GetEntitiesInVolume
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntitiesInVolume

Adds matching entities inside a volume to the destination item set.

```lua
GetEntitiesInVolume(volume: integer, itemSet: integer, entityClass: integer): integer
```

## Parameters

- `volume` (integer): Handle of the search volume, created before the query.
- `itemSet` (integer): Destination item-set handle created by the caller. The query appends matches.
- `entityClass` (integer): Entity class filter. 1 selects peds and 2 vehicles. Code 3 selects a third class, probably objects, used in model-based lookups. Observed values (2, 3, 1).

## Returns

Number of matches added to the item set.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
local set = CreateItemSet(true)
print(GetEntitiesInVolume(zone, set, 0))
```

See also: GetEntitiesNearPoint, GetMatchingEntities
