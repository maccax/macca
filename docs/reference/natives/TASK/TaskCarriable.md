---
name: TaskCarriable
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskCarriable

Assigns an action involving a carriable entity.

```lua
TaskCarriable(ped: Ped, actionHash: Hash, targetEntity: Entity, mode: integer, optionA: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `actionHash` (Hash): 32-bit identifier of the requested carriable action. Observed values include 0xF381087C, 0.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed. Observed values include 0.
- `optionA` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed. Observed values include 0.

## Returns

No return value.

## Notes

Client only.
