---
name: CollectableGetSubcategory
kind: native
category: COLLECTABLE
status: experimental
confidence: verified
---

# CollectableGetSubcategory

Looks up the subcategory of a collectable.

```lua
CollectableGetSubcategory(collectableHash: Hash): Hash
```

## Parameters

- `collectableHash` (Hash): Definition key of the individual collectable being queried or counted.

## Returns

The subcategory key, or 0 when the definition cannot be found.

## Notes

Client only.

See also: CollectableCategoryGetNumCollectables, CollectableIncrementNumFound, CollectableCategoryGetNumFound
