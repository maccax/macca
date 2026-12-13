---
name: WaypointPlaybackStartShootingAtCoord
kind: native
category: TASK
status: experimental
confidence: probable
---

# WaypointPlaybackStartShootingAtCoord

Starts shooting at a position during waypoint playback.

```lua
WaypointPlaybackStartShootingAtCoord(ped: Ped, aimPosition: vector3, modeSwitch: boolean, firingFlags: uint32, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `aimPosition` (vector3): World position used for aiming.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `firingFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only.
