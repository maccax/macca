---
name: WaypointPlaybackStartAimingAtPed
kind: native
category: TASK
status: stable
confidence: strong
---

# WaypointPlaybackStartAimingAtPed

Starts aiming at a ped during waypoint playback.

```lua
WaypointPlaybackStartAimingAtPed(ped: Ped, targetPed: Ped, aimOption: boolean, aimTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `aimOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `aimTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard', on their recorded round, aims at the player
local function aimAtMe(guard)
    WaypointPlaybackStartAimingAtPed(guard, PlayerPedId(), true, 1.0)
end
```
