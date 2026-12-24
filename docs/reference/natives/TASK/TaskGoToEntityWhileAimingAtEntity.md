---
name: TaskGoToEntityWhileAimingAtEntity
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGoToEntityWhileAimingAtEntity

Approaches one entity while aiming at another.

```lua
TaskGoToEntityWhileAimingAtEntity(ped: Ped, target: Entity, aimAt: Entity, moveBlendRatio: number, stopDistance: number, mode: integer, aimFlags: uint32, aimOption: integer = 0): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `target` (Entity): Live target entity.
- `aimAt` (Entity): Entity to aim at.
- `moveBlendRatio` (number): Requested movement blend ratio.
- `stopDistance` (number): Requested stopping distance.
- `mode` (integer): Task mode. Use a known valid value.
- `aimFlags` (uint32): Aiming flags. The mask 64 is tested.
- `aimOption` (integer): Integer aiming option. Exact effect unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' walks up to the player and aims at 'suspect'
local function comeAiming(guard, suspect)
    TaskGoToEntityWhileAimingAtEntity(guard, PlayerPedId(), suspect, 1.0, 2.0, 0, 0)
end
```
