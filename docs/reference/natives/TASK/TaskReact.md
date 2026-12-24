---
name: TaskReact
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskReact

Assigns a reaction to the specified stimulus.

```lua
TaskReact(ped: Ped, targetEntity: Entity, position: vector3, reactionId: integer, radius: number, reactionTuning: number, reactionFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `position` (vector3): World position in x, y, z order.
- `reactionId` (integer): Numeric identifier of the reaction to request.
- `radius` (number): Radius of the relevant area in world distance units. Observed values include 5.
- `reactionTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include 0.
- `reactionFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed. Observed values include 4.

## Returns

No return value.

## Notes

Client only. The third argument can be a world position used as the stimulus location. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' reacts to the player
local function react(ped, reaction)
    local me = PlayerPedId()
    TaskReact(ped, me, GetEntityCoords(me), reaction, 5.0, 0.0, 0)
end
```
