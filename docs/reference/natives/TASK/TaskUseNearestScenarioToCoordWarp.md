---
name: TaskUseNearestScenarioToCoordWarp
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskUseNearestScenarioToCoordWarp

Moves the ped directly into a scenario near the specified position.

```lua
TaskUseNearestScenarioToCoordWarp(ped: Ped, position: vector3, radius: number, durationMs: integer, optionA: boolean = false, optionB: boolean = false, optionC: boolean = false, optionD: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in metres.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionC` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionD` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskUseNearestScenarioToCoordWarp(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, 2000, true, true, true, true)
```
