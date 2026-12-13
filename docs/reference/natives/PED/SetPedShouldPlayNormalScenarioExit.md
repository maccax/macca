---
name: SetPedShouldPlayNormalScenarioExit
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedShouldPlayNormalScenarioExit

Requests a normal exit from the current scenario.

```lua
SetPedShouldPlayNormalScenarioExit(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only.

See also: SetPedShouldPlayImmediateScenarioExit, SetPedShouldPlayCombatScenarioExit, SetPedShouldPlayFleeScenarioExit, SetPedShouldPlayDirectedNormalScenarioExit, SetPedShouldPlayEmotionalScenarioExit
