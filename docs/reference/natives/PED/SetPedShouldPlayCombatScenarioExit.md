---
name: SetPedShouldPlayCombatScenarioExit
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedShouldPlayCombatScenarioExit

Requests a combat exit from the current scenario oriented toward a point.

```lua
SetPedShouldPlayCombatScenarioExit(ped: Ped, position: vector3, lookIntensity: integer): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `lookIntensity` (integer): Strength selector for the orientation of the scenario exit. Observed values include 3.

## Returns

true if the active scenario task accepted the exit request.

## Notes

Client only.

See also: SetPedShouldPlayImmediateScenarioExit, SetPedShouldPlayNormalScenarioExit, SetPedShouldPlayFleeScenarioExit, SetPedShouldPlayDirectedNormalScenarioExit, SetPedShouldPlayEmotionalScenarioExit
