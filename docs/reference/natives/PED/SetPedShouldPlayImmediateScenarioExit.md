---
name: SetPedShouldPlayImmediateScenarioExit
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedShouldPlayImmediateScenarioExit

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests immediate exit from the current scenario.

```lua
SetPedShouldPlayImmediateScenarioExit(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only.

See also: SetPedShouldPlayNormalScenarioExit, SetPedShouldPlayCombatScenarioExit, SetPedShouldPlayFleeScenarioExit, SetPedShouldPlayDirectedNormalScenarioExit, SetPedShouldPlayEmotionalScenarioExit
