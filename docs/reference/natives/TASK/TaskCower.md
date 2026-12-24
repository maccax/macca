---
name: TaskCower
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskCower

Tells the ped to cower.

```lua
TaskCower(ped: Ped, durationMs: integer, targetEntity: Entity, mode: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'ped' is afraid of the player, for ten seconds
local function fearMe(ped)
    TaskCower(ped, 10000, PlayerPedId(), 0)
end
```
