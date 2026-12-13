---
name: CollectableGetNumFound
kind: native
category: COLLECTABLE
status: experimental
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

Client only.

See also: CollectableGetCategory, CollectableCategoryGetNumFound, CollectableCategoryGetNumCollectables
