---
name: GetScenarioPointsInArea
kind: native
category: TASK
status: experimental
confidence: guess
---

# GetScenarioPointsInArea

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Collects scenario points near a world position and returns a count.

```lua
GetScenarioPointsInArea(position: vector3, radius: number, pointsOut: out<ScenarioPoint[]>): integer
```

## Parameters

- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in metres. Seen in the game: 1.25, 9, 20.
- `pointsOut` (out<ScenarioPoint[]>): Writable collection for the scenario-point references found.

## Returns

Number of points collected.

## Notes

Client only. No Lua binding for this reference layout. The caller must provide a writable collection compatible with the scenario query.

## Example

```lua
-- GetScenarioPointsInArea requires a typed binding for reference arguments.
```
