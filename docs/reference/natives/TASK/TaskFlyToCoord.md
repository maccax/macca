---
name: TaskFlyToCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskFlyToCoord

Directs a flying ped towards a position.

```lua
TaskFlyToCoord(ped: Ped, speed: number, destination: vector3, optionA: boolean, modeSwitch: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `destination` (vector3): World position to reach, in x, y, z order.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'bird' flies to this place
local function flyTo(bird, place)
    TaskFlyToCoord(bird, 1.0, place, true, true)
end
```
