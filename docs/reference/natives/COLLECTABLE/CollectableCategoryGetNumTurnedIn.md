---
name: CollectableCategoryGetNumTurnedIn
kind: native
category: COLLECTABLE
status: experimental
confidence: verified
---

# CollectableCategoryGetNumTurnedIn

Counts collectables handed in for a category or subcategory.

```lua
CollectableCategoryGetNumTurnedIn(categoryHash: Hash, subcategoryHash: Hash = 0): integer
```

## Parameters

- `categoryHash` (Hash): Collectable category key, as returned by CollectableGetCategory.
- `subcategoryHash` (Hash): Use 0 for the category total. A nonzero subcategory key takes precedence over the category key.

## Returns

Number handed in for the selected category or subcategory. A missing entry returns zero.

## Notes

Client only.

See also: CollectableGetNumTurnedIn, CollectableIncrementNumFound, CollectableGetSubcategory
