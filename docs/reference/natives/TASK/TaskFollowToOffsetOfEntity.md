---
name: TaskFollowToOffsetOfEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskFollowToOffsetOfEntity

Tells the ped to follow an entity at a relative offset.

```lua
TaskFollowToOffsetOfEntity(ped: Ped, targetEntity: Entity, offset: vector3, moveBlendRatio: number, timeoutMs: integer, stopDistance: number, modeSwitch: boolean, followOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `offset` (vector3): Offset relative to the reference entity along its axes.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `stopDistance` (number): Distance from the destination at which to stop.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `followOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'friend' walks one metre to the right of the player
local function walkWithMe(friend)
    TaskFollowToOffsetOfEntity(friend, PlayerPedId(), vector3(1.0, 0.0, 0.0), 1.0, -1, 0.5, true)
end
```
