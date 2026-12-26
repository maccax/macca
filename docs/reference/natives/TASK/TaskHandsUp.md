---
name: TaskHandsUp
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskHandsUp

Asks the ped to raise their hands. At creation, values over 20,000 ms and -1 become 20,000 ms. Other nonpositive values are rejected.

```lua
TaskHandsUp(ped: Ped, durationMs: integer, targetPed: Ped, mode: integer, optionA: integer = 0): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `targetPed` (Ped): Other character serving as the target.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- 'ped' raises their hands for ten seconds, in front of the player
local function handsUp(ped)
    TaskHandsUp(ped, 10000, PlayerPedId(), 0)
end
```
