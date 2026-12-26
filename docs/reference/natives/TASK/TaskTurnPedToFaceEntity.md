---
name: TaskTurnPedToFaceEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskTurnPedToFaceEntity

Makes the ped turn towards an entity.

```lua
TaskTurnPedToFaceEntity(ped: Ped, targetEntity: Entity, durationMs: integer, turnTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `turnTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet. Seen in the game: -1.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. The final public parameter is a float. Its physical meaning is not confirmed yet. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'ped' turns towards the player, within two seconds
local function faceMe(ped)
    TaskTurnPedToFaceEntity(ped, PlayerPedId(), 2000, -1.0)
end
```
