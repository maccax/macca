---
name: CollectableGetNumTurnedIn
kind: native
category: COLLECTABLE
status: stable
confidence: verified
---

# CollectableGetNumTurnedIn

Reads the handed-in count for one collectable.

```lua
CollectableGetNumTurnedIn(collectableHash: Hash): integer
```

## Parameters

- `collectableHash` (Hash): Definition key of the individual collectable being queried or counted.

## Returns

Number of instances handed in for this collectable, or zero if it is missing.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CollectableGetNumTurnedIn(collectableHash))
```

See also: CollectableCategoryGetNumTurnedIn, CollectableIncrementNumFound, CollectableGetSubcategory
