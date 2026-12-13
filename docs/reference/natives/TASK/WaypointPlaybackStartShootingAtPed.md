---
name: WaypointPlaybackStartShootingAtPed
kind: native
category: TASK
status: experimental
confidence: probable
---

# WaypointPlaybackStartShootingAtPed

Starts shooting at a ped during waypoint playback.

```lua
WaypointPlaybackStartShootingAtPed(ped: Ped, targetPed: Ped, modeSwitch: boolean, firingFlags: uint32, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `firingFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only.
