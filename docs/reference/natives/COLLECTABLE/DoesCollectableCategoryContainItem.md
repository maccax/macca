---
name: DoesCollectableCategoryContainItem
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# DoesCollectableCategoryContainItem

Checks whether a collectable category contains an entry for the given key.

```lua
DoesCollectableCategoryContainItem(categoryId: integer, itemId: integer): boolean
```

## Parameters

- `categoryId` (integer): Category key to inspect.
- `itemId` (integer): Key of the item to find in the category.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesCollectableCategoryContainItem(0, 0))
```
