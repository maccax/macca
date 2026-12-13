---
name: TaskWalkAway
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskWalkAway

Tells the ped to walk away from an entity.

```lua
TaskWalkAway(ped: Ped, targetEntity: Entity): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.

## Returns

No return value.

## Notes

Client only.
