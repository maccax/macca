---
name: SetPedShouldPlayEmotionalScenarioExit
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedShouldPlayEmotionalScenarioExit

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests an emotional scenario exit directed toward a point.

```lua
SetPedShouldPlayEmotionalScenarioExit(ped: Ped, position: vector3, lookIntensity: integer): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in metres.
- `lookIntensity` (integer): Strength selector for the orientation of the scenario exit.

## Returns

true if the active scenario task accepted the exit request.

## Notes

Experimental.

See also: SetPedShouldPlayImmediateScenarioExit, SetPedShouldPlayNormalScenarioExit, SetPedShouldPlayCombatScenarioExit, SetPedShouldPlayFleeScenarioExit, SetPedShouldPlayDirectedNormalScenarioExit
