---
name: CollectableCategoryGetNumCollectables
kind: native
category: COLLECTABLE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CollectableCategoryGetNumCollectables(categoryHash))
```

See also: CollectableGetSubcategory, CollectableCategoryGetNumFound, CollectableIncrementNumFound
