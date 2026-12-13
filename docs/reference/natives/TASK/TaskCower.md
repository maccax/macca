---
name: TaskCower
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskCower

Tells the ped to cower.

```lua
TaskCower(ped: Ped, durationMs: integer, targetEntity: Entity, mode: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client only.
