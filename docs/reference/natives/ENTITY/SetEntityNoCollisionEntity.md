---
name: SetEntityNoCollisionEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityNoCollisionEntity

Disables collisions between a specific pair of entities.

```lua
SetEntityNoCollisionEntity(entity: Entity, otherEntity: Entity, pairOption: boolean = false): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `otherEntity` (Entity): Handle of the second entity in the pair.
- `pairOption` (boolean): Selects how the pair restriction is registered. Its lifetime is not confirmed yet. Seen in the game: 0, 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the player walks through the crate they carry
local function letThrough(crate)
    SetEntityNoCollisionEntity(PlayerPedId(), crate)
end
```

See also: GetEntityBoneIndexByName, HasAnimEventFired, ApplyForceToEntity
