---
name: TaskEvasiveAnim
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskEvasiveAnim

Assigns an evasive animation relative to an entity.

```lua
TaskEvasiveAnim(ped: Ped, targetEntity: Entity, mode: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' jumps out of the way of a car
local function dodge(ped, car)
    TaskEvasiveAnim(ped, car, 0)
end
```
