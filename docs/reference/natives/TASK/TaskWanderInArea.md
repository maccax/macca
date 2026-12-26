---
name: TaskWanderInArea
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskWanderInArea

Directs the ped to wander within an area.

```lua
TaskWanderInArea(ped: Ped, position: vector3, radius: number, wanderTuning: number, pauseTuning: number, wanderOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in metres.
- `wanderTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.
- `pauseTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.
- `wanderOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. The first wander timing or distance setting must be less than or equal to the second. Their individual units are not confirmed yet. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'ped' walks around within 15 metres of where they stand
local function wander(ped)
    TaskWanderInArea(ped, GetEntityCoords(ped), 15.0, 3.0, 6.0)
end
```
