---
name: IsEntityFrozen
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityFrozen

Tests whether the entity's position is frozen.

```lua
IsEntityFrozen(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity's position is frozen.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityFrozen(PlayerPedId()))
```

See also: FreezeEntityPosition
