---
name: TaskBark
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskBark

Directs an animal ped to bark at a target.

```lua
TaskBark(ped: Ped, targetEntity: Entity, modeSwitch: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
