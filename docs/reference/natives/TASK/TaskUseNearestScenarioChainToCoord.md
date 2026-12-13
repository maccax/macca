---
name: TaskUseNearestScenarioChainToCoord
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskUseNearestScenarioChainToCoord

Directs the ped to a nearby chain of scenarios.

```lua
TaskUseNearestScenarioChainToCoord(ped: Ped, position: vector3, radius: number, durationMs: integer, optionA: boolean, optionB: boolean, optionC: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in world distance units.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionC` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
