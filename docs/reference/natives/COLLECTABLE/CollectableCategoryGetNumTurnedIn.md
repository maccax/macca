---
name: CollectableCategoryGetNumTurnedIn
kind: native
category: COLLECTABLE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CollectableCategoryGetNumTurnedIn(categoryHash))
```

See also: CollectableGetNumTurnedIn, CollectableIncrementNumFound, CollectableGetSubcategory
