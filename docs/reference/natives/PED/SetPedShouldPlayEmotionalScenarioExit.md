---
name: SetPedShouldPlayEmotionalScenarioExit
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedShouldPlayEmotionalScenarioExit

Requests an emotional scenario exit directed toward a point.

```lua
SetPedShouldPlayEmotionalScenarioExit(ped: Ped, position: vector3, lookIntensity: integer): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `lookIntensity` (integer): Strength selector for the orientation of the scenario exit.

## Returns

true if the active scenario task accepted the exit request.

## Notes

Experimental.

See also: SetPedShouldPlayImmediateScenarioExit, SetPedShouldPlayNormalScenarioExit, SetPedShouldPlayCombatScenarioExit, SetPedShouldPlayFleeScenarioExit, SetPedShouldPlayDirectedNormalScenarioExit
