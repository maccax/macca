---
name: WaypointPlaybackStartAimingAtPed
kind: native
category: TASK
status: experimental
confidence: probable
---

# WaypointPlaybackStartAimingAtPed

Starts aiming at a ped during waypoint playback.

```lua
WaypointPlaybackStartAimingAtPed(ped: Ped, targetPed: Ped, aimOption: boolean, aimTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `aimOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `aimTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only.
