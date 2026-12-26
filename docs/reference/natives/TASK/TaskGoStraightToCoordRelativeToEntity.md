---
name: TaskGoStraightToCoordRelativeToEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGoStraightToCoordRelativeToEntity

Moves the ped straight to an offset from an entity. Only the low bit of the last integer is used.

```lua
TaskGoStraightToCoordRelativeToEntity(ped: Ped, targetEntity: Entity, offset: vector3, speed: number, timeoutMs: integer, optionBit: integer = 0): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `offset` (vector3): Offset relative to the reference entity along its axes.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `optionBit` (integer): Only its first bit counts.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- this guard comes and stands behind the player
local function behindMe(guard)
    TaskGoStraightToCoordRelativeToEntity(guard, PlayerPedId(), vector3(0.0, -1.5, 0.0), 1.0, 10000)
end
```
