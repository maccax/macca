---
name: IsPedActiveInScenario
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsPedActiveInScenario

Checks whether the ped is active in a scenario.

```lua
IsPedActiveInScenario(ped: Ped, scenarioFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioFilter` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

true if the ped is active in a scenario, otherwise false.

## Notes

Client only.
