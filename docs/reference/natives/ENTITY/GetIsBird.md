---
name: GetIsBird
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetIsBird

Tests whether the entity is a bird.

```lua
GetIsBird(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is a bird.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetIsBird(PlayerPedId()))
```

See also: GetIsAnimal
