---
name: CollectableIncrementNumFound
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# CollectableIncrementNumFound

Increments the found count for one collectable.

```lua
CollectableIncrementNumFound(collectableHash: Hash, amount: integer): void
```

## Parameters

- `collectableHash` (Hash): Definition key of the individual collectable being queried or counted.
- `amount` (integer): Number of finds to add. The observed increment is 1. Effects of zero or negative amounts are unknown. Observed literals include 1.

## Returns

No return value.

## Notes

Client only.

See also: CollectableGetSubcategory, CollectableCategoryGetNumCollectables, CollectableCategoryGetNumTurnedIn
