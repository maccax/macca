---
name: IsPedExitingScenario
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsPedExitingScenario

Checks whether the ped is leaving a scenario.

```lua
IsPedExitingScenario(ped: Ped, scenarioFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioFilter` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

true if the ped is leaving a scenario, otherwise false.

## Notes

Client only.
