---
name: IsEntityTouchingEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityTouchingEntity

Tests whether the entities are touching.

```lua
IsEntityTouchingEntity(entity: Entity, otherEntity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `otherEntity` (Entity): Handle of the second entity in the pair.

## Returns

True if the entities are touching.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- does the player touch this car?
local function touches(car)
    return IsEntityTouchingEntity(PlayerPedId(), car)
end
```

See also: GetEntityForwardVector
