---
name: SetPedShouldPlayDirectedNormalScenarioExit
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedShouldPlayDirectedNormalScenarioExit

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a normal scenario exit directed toward a point.

```lua
SetPedShouldPlayDirectedNormalScenarioExit(ped: Ped, position: vector3): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in metres.

## Returns

true if the active scenario task accepted the exit request.

## Notes

Client only.

See also: SetPedShouldPlayImmediateScenarioExit, SetPedShouldPlayNormalScenarioExit, SetPedShouldPlayCombatScenarioExit, SetPedShouldPlayFleeScenarioExit, SetPedShouldPlayEmotionalScenarioExit
