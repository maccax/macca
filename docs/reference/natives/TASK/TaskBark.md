---
name: TaskBark
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskBark

Directs an animal ped to bark at a target.

```lua
TaskBark(ped: Ped, targetEntity: Entity, modeSwitch: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'dog' barks at the player
local function barkAtMe(dog)
    TaskBark(dog, PlayerPedId(), true)
end
```
