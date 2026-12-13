---
name: CollectableCategoryGetNumCollectables
kind: native
category: COLLECTABLE
status: experimental
confidence: verified
---

# CollectableCategoryGetNumCollectables

Counts collectables defined in a category or subcategory.

```lua
CollectableCategoryGetNumCollectables(categoryHash: Hash, subcategoryHash: Hash = 0): integer
```

## Parameters

- `categoryHash` (Hash): Collectable category key, as returned by CollectableGetCategory.
- `subcategoryHash` (Hash): Use 0 for the category total. A nonzero subcategory key takes precedence over the category key. Observed literals include 0x00000000.

## Returns

Total number of defined collectables in the selected category or subcategory. A missing category returns zero.

## Notes

Client only.

See also: CollectableGetSubcategory, CollectableCategoryGetNumFound, CollectableIncrementNumFound
