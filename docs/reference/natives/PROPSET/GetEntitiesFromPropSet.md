---
name: GetEntitiesFromPropSet
kind: native
category: PROPSET
status: stable
confidence: strong
---

# GetEntitiesFromPropSet

Adds matching members of a prop set to an item set.

```lua
GetEntitiesFromPropSet(propSet: Entity, itemSet: integer, modelId: Model, filterOptionA: boolean = false, filterOptionB: boolean = false): integer
```

## Parameters

- `propSet` (Entity): Reference of the instantiated prop set.
- `itemSet` (integer): Destination item-set handle created by the caller. The query appends matches.
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `filterOptionA` (boolean): Selects a separate member-enumeration path. A model ID of zero omits the model filter.
- `filterOptionB` (boolean): Enables a temporary query mode only if filterOptionA is false. Its effect on membership is not confirmed yet.

## Returns

Number of matching members reported by the query.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- propSet: what GetVehiclePropSet gave.
local set = CreateItemSet(true)
print(GetEntitiesFromPropSet(propSet, set, 'akane', true, true))
```
