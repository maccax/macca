---
name: TaskGoToEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGoToEntity

Moves the ped towards an entity until it reaches the stopping distance or the time runs out.

```lua
TaskGoToEntity(ped: Ped, targetEntity: Entity, durationMs: integer, stopDistance: number, moveBlendRatio: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Seen in the game: 20000, -1, 8000, 4000.
- `stopDistance` (number): Distance from the destination at which to stop. Seen in the game: 0.5, 3, 0, 4, 0.2, 1.0.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait. Seen in the game: 0.25, 1.0, 1.5, 1.02.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. It looks for its way first: GetNavmeshRouteResult reads 1 for one to three seconds, then 3, and only then does the ped walk (seen in game on 24/12/2026).

## Example

```lua
-- 'ped' walks up to the player and stops two metres away, within 20 seconds
local function comeToMe(ped)
    TaskGoToEntity(ped, PlayerPedId(), 20000, 2.0, 1.0)
end
```
