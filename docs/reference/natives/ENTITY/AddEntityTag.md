---
name: AddEntityTag
kind: native
category: ENTITY
status: stable
confidence: strong
---

# AddEntityTag

Adds the tag to the entity and creates its component if needed.

```lua
AddEntityTag(entity: Entity, tagHash: Hash): void
```

## Parameters

- `entity` (Entity): World entity reference.
- `tagHash` (Hash): Key of the tag to add.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddEntityTag(PlayerPedId(), tagHash)
```
