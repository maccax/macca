---
name: CollectableCategoryGetNumFound
kind: native
category: COLLECTABLE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CollectableCategoryGetNumFound(categoryHash))
```

See also: CollectableGetNumFound, CollectableCategoryGetNumCollectables, CollectableGetCategory
