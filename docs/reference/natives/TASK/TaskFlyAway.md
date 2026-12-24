---
name: TaskFlyAway
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskFlyAway

Tells a flying ped to fly away from an entity.

```lua
TaskFlyAway(ped: Ped, targetEntity: Entity): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'bird' flies away from the player
local function scare(bird)
    TaskFlyAway(bird, PlayerPedId())
end
```
