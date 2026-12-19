---
name: CanOverridePerscharOwnerPriority
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# CanOverridePerscharOwnerPriority

Returns true if no owner is recognized or the owner's priority number is strictly above the threshold. Does not transfer ownership.

```lua
CanOverridePerscharOwnerPriority(character: Entity, threshold: uint32): boolean
```

## Parameters

- `character` (Entity): Reference to the persistent character.
- `threshold` (uint32): Requested priority byte, smaller values take precedence.

## Returns

Boolean.

## Notes

Experimental client call.
