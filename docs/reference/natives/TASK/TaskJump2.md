---
name: TaskJump2
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskJump2

Assigns an alternative jump task with a target.

```lua
TaskJump2(ped: Ped, destination: vector3, targetEntity: Entity): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `destination` (vector3): Likely jump position, separate from the target reference.
- `targetEntity` (Entity): Entity used as the target or reference for the action.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' jumps to this place; 0: without a target
local function jumpTo(ped, place)
    TaskJump2(ped, place, 0)
end
```
