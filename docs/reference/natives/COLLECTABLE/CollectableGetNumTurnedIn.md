---
name: CollectableGetNumTurnedIn
kind: native
category: COLLECTABLE
status: experimental
confidence: verified
---

# CollectableGetNumTurnedIn

Reads the handed-in count for one collectable.

```lua
CollectableGetNumTurnedIn(collectableHash: Hash): integer
```

## Parameters

- `collectableHash` (Hash): Definition key of the individual collectable being queried or counted.

## Returns

Number of instances handed in for this collectable, or zero if it is missing.

## Notes

Client only.

See also: CollectableCategoryGetNumTurnedIn, CollectableIncrementNumFound, CollectableGetSubcategory
