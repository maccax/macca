---
name: CollectNearbyItemsInSet
kind: native
category: ITEMSET
status: stable
confidence: strong
---

# CollectNearbyItemsInSet

Runs a spatial query around a point and uses the remaining capacity of the target set to limit each batch to at most 32 entries.

```lua
CollectNearbyItemsInSet(position: vector3, radius: number, itemSetId: integer): void
```

## Parameters

- `position` (vector3): Position supplied as three coordinates.
- `radius` (number): Search radius around the supplied point. The unit and accepted bounds are not known yet.
- `itemSetId` (integer): Identifier of the destination set whose remaining capacity limits the query.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
CollectNearbyItemsInSet(GetEntityCoords(PlayerPedId()), 1.0, 0)
```
