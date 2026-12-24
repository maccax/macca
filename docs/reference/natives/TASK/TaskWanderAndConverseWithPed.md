---
name: TaskWanderAndConverseWithPed
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskWanderAndConverseWithPed

Directs two peds to wander and converse.

```lua
TaskWanderAndConverseWithPed(ped: Ped, targetPed: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- two people walk and talk together
local function chat(ped, other)
    TaskWanderAndConverseWithPed(ped, other)
end
```
