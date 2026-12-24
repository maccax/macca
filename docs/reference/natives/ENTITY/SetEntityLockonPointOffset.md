---
name: SetEntityLockonPointOffset
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityLockonPointOffset

Offsets the point used to lock on to this entity.

```lua
SetEntityLockonPointOffset(entity: Entity, offset: vector3): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- players aim at the head of this character, not at the chest
local function aimHigher(ped)
    SetEntityLockonPointOffset(ped, vector3(0.0, 0.0, 0.5))
end
```
