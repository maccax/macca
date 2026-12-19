---
name: RemoveEntityTag
kind: native
category: PED
status: stable
confidence: strong
---

# RemoveEntityTag

Removes the specified tag if the entity has the required component.

```lua
RemoveEntityTag(entity: Entity, tagHash: Hash): void
```

## Parameters

- `entity` (Entity): Entity carrying the tag.
- `tagHash` (Hash): Key of the tag to remove.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveEntityTag(PlayerPedId(), tagHash)
```
