---
name: RemoveEntityFromAssociation
kind: native
category: ENTITY
status: stable
confidence: strong
---

# RemoveEntityFromAssociation

Removes a matching entry from a shared association list and processes the entity reference.

```lua
RemoveEntityFromAssociation(packedId: int64, entity: Entity): void
```

## Parameters

- `packedId` (int64): Identifier passed in packed form. The full field layout is not known yet.
- `entity` (Entity): World entity reference.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveEntityFromAssociation(0, PlayerPedId())
```
