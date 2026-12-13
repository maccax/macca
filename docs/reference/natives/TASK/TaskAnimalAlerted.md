---
name: TaskAnimalAlerted
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskAnimalAlerted

Assigns an alerted behaviour to an animal ped.

```lua
TaskAnimalAlerted(ped: Ped, targetEntity: Entity, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.

## Returns

No return value.

## Notes

Client only.
