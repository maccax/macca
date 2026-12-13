---
name: GetEntitiesFromPropSet
kind: native
category: PROPSET
status: experimental
confidence: probable
---

# GetEntitiesFromPropSet

Adds matching members of a prop set to an item set.

```lua
GetEntitiesFromPropSet(propSet: PropSet, itemSet: integer, modelId: int64, filterOptionA: boolean, filterOptionB: boolean): integer
```

## Parameters

- `propSet` (PropSet): Reference of the instantiated prop set.
- `itemSet` (integer): Destination item-set handle created by the caller. The query appends matches.
- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `filterOptionA` (boolean): Selects a separate member-enumeration path. A model ID of zero omits the model filter.
- `filterOptionB` (boolean): Enables a temporary query mode only if filterOptionA is false. Its effect on membership is unconfirmed.

## Returns

Number of matching members reported by the query.

## Notes

Experimental client call.
