---
name: IsEntityFullyLooted
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityFullyLooted

Tests whether the entity has been fully looted.

```lua
IsEntityFullyLooted(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity has been fully looted.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityFullyLooted(PlayerPedId()))
```

See also: IsMapEntityPinned, UnpinMapEntity
