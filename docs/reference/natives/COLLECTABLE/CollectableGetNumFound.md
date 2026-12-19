---
name: CollectableGetNumFound
kind: native
category: COLLECTABLE
status: stable
confidence: verified
---

# CollectableGetNumFound

Reads the found count for one collectable.

```lua
CollectableGetNumFound(collectableHash: Hash): integer
```

## Parameters

- `collectableHash` (Hash): Definition key of the individual collectable being queried or counted. Observed literals include 0x459290FB, 0x53C7AD65, 0x252DBD4A.

## Returns

Number of finds for the specified collectable, or zero on a missing entry.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CollectableGetNumFound(collectableHash))
```

See also: CollectableGetCategory, CollectableCategoryGetNumFound, CollectableCategoryGetNumCollectables
