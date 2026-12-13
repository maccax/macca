---
name: WaypointPlaybackStartShootingAtEntity
kind: native
category: TASK
status: experimental
confidence: probable
---

# WaypointPlaybackStartShootingAtEntity

Starts shooting at an entity during waypoint playback.

```lua
WaypointPlaybackStartShootingAtEntity(ped: Ped, targetEntity: Entity, modeSwitch: boolean, firingFlags: uint32, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `firingFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only.
