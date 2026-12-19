---
name: CollectableGetCategory
kind: native
category: COLLECTABLE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CollectableGetCategory(collectableHash))
```

See also: CollectableGetNumFound, CollectableCategoryGetNumFound, CollectableCategoryGetNumCollectables
