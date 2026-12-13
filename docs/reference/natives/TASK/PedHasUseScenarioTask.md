---
name: PedHasUseScenarioTask
kind: native
category: TASK
status: experimental
confidence: strong
---

# PedHasUseScenarioTask

Checks whether the ped has a task to use a scenario.

```lua
PedHasUseScenarioTask(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped has a task to use a scenario, otherwise false.

## Notes

Client only.
