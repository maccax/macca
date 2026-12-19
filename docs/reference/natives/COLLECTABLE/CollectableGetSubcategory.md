---
name: CollectableGetSubcategory
kind: native
category: COLLECTABLE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CollectableGetSubcategory(collectableHash))
```

See also: CollectableCategoryGetNumCollectables, CollectableIncrementNumFound, CollectableCategoryGetNumFound
