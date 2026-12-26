---
name: WaypointPlaybackStartShootingAtPed
kind: native
category: TASK
status: stable
confidence: strong
---

# WaypointPlaybackStartShootingAtPed

Starts shooting at a ped during playback. Use zero for the shooter's firing pattern or the default burst.

```lua
WaypointPlaybackStartShootingAtPed(ped: Ped, targetPed: Ped, modeSwitch: boolean, firingPattern: Hash, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `firingPattern` (Hash): The hash of a firing pattern; 0: the one of the ped.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WaypointPlaybackStartShootingAtPed(ped, targetPed, modeSwitch, firingPattern, firingTuning)
```
