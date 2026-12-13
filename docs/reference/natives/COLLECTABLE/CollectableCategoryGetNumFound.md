---
name: CollectableCategoryGetNumFound
kind: native
category: COLLECTABLE
status: experimental
confidence: verified
---

# CollectableCategoryGetNumFound

Counts finds for a collectable category or subcategory.

```lua
CollectableCategoryGetNumFound(categoryHash: Hash, subcategoryHash: Hash = 0): integer
```

## Parameters

- `categoryHash` (Hash): Collectable category key, as returned by CollectableGetCategory. Observed literals include 0x6F773578.
- `subcategoryHash` (Hash): Use 0 for the category total. A nonzero subcategory key takes precedence over the category key. Observed literals include 0x00000000.

## Returns

Number found in the selected category or subcategory, or zero if it is missing.

## Notes

Client only.

See also: CollectableGetNumFound, CollectableCategoryGetNumCollectables, CollectableGetCategory
