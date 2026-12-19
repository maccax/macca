---
name: DoesPerscharOwnerMatch
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# DoesPerscharOwnerMatch

Checks both parts of the persistent character's owner identity against a context identifier and an 8-bit tag.

```lua
DoesPerscharOwnerMatch(character: Entity, contextId: uint32, ownerTag: uint32): boolean
```

## Parameters

- `character` (Entity): Live persistent-character reference.
- `contextId` (uint32): Identifier for the owning context.
- `ownerTag` (uint32): Owner tag from 0 through 255.

## Returns

Boolean result of the operation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPerscharOwnerMatch(PlayerPedId(), 0, 0))
```
