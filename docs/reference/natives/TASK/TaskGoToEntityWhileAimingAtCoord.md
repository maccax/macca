---
name: TaskGoToEntityWhileAimingAtCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGoToEntityWhileAimingAtCoord

Moves the ped towards an entity while aiming at a point.

```lua
TaskGoToEntityWhileAimingAtCoord(ped: Ped, targetEntity: Entity, aimPosition: vector3, moveBlendRatio: number, stopDistance: number, mode: integer, aimFlags: uint32, optionA: integer = 0): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `aimPosition` (vector3): World position used for aiming.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `stopDistance` (number): Distance from the destination at which to stop.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `aimFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' walks up to the player and aims at a place
local function comeAiming(guard, target)
    TaskGoToEntityWhileAimingAtCoord(guard, PlayerPedId(), target, 1.0, 2.0, 0, 0)
end
```
