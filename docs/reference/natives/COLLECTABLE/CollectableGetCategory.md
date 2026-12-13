---
name: CollectableGetCategory
kind: native
category: COLLECTABLE
status: experimental
confidence: verified
---

# CollectableGetCategory

Looks up the category of a collectable.

```lua
CollectableGetCategory(collectableHash: Hash): Hash
```

## Parameters

- `collectableHash` (Hash): Definition key of the individual collectable being queried or counted.

## Returns

The collectable category key, or 0 when the definition cannot be found.

## Notes

Client only.

See also: CollectableGetNumFound, CollectableCategoryGetNumFound, CollectableCategoryGetNumCollectables
