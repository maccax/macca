---
name: TaskWanderStandard
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskWanderStandard

Lets the ped wander using its standard wander task.

```lua
TaskWanderStandard(ped: Ped, wanderTuning: number, wanderFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `wanderTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: 40000.
- `wanderFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet. Seen in the game: 0, 1.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. 40000 is an observed value of the floating-point setting. Its unit is not confirmed yet. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'ped' goes for a walk in the city
local function wander(ped)
    TaskWanderStandard(ped, 10.0, 10)
end
```
