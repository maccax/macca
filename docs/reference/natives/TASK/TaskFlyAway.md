---
name: TaskFlyAway
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskFlyAway

Tells a flying ped to fly away from an entity.

```lua
TaskFlyAway(ped: Ped, targetEntity: Entity): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.

## Returns

No return value.

## Notes

Client only.
