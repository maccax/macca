---
name: TryClaimPerscharOwnership
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# TryClaimPerscharOwnership

Tries to assign the persistent character to the specified thread. An existing matching owner also succeeds. A lower or equal current tag can block a takeover.

```lua
TryClaimPerscharOwnership(character: Entity, contextId: uint32, ownerTag: uint32): boolean
```

## Parameters

- `character` (Entity): Live persistent-character reference.
- `contextId` (uint32): Identifier for the owning context.
- `ownerTag` (uint32): Owner discriminator in the range 0 through 255.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.
