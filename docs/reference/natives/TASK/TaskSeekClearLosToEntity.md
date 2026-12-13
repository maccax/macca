---
name: TaskSeekClearLosToEntity
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskSeekClearLosToEntity

Directs the ped to seek a clear line of sight to an entity.

```lua
TaskSeekClearLosToEntity(ped: Ped, targetEntity: Entity, distance: number, moveBlendRatio: number, searchTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `distance` (number): Distance requested by the operation, in world distance units.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.
- `searchTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only.
