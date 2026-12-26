---
name: TaskWanderInVolumeShape
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskWanderInVolumeShape

Asks the ped to wander within a recognized volume shape. An option adds scenario handling.

```lua
TaskWanderInVolumeShape(ped: Ped, shapeId: integer, wanderTuning: number, pauseTuning: number, useScenarioWrapper: boolean): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `shapeId` (integer): Shape ID accepted by the closest point query.
- `wanderTuning` (number): First wander setting, unit unknown.
- `pauseTuning` (number): Second wander setting, effect on pauses not confirmed yet.
- `useScenarioWrapper` (boolean): True to include the shared scenario handling.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskWanderInVolumeShape(PlayerPedId(), 0, 1.0, 1.0, true)
```
