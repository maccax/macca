---
name: TaskTurnPedToFaceEntity
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskTurnPedToFaceEntity

Makes the ped turn towards an entity.

```lua
TaskTurnPedToFaceEntity(ped: Ped, targetEntity: Entity, durationMs: integer, turnTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds.
- `turnTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include -1.

## Returns

No return value.

## Notes

Client only. The final public parameter is a float. Its physical meaning is unconfirmed.
