---
name: TryClaimPerscharOwnership
kind: native
category: PERSCHAR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(TryClaimPerscharOwnership(PlayerPedId(), 0, 0))
```
