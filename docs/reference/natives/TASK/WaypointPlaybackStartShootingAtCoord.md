---
name: WaypointPlaybackStartShootingAtCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# WaypointPlaybackStartShootingAtCoord

Starts shooting at a point during playback. The fourth argument identifies a firing pattern. Zero uses the ped's pattern or the default burst.

```lua
WaypointPlaybackStartShootingAtCoord(ped: Ped, aimPosition: vector3, modeSwitch: boolean, firingPattern: Hash, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `aimPosition` (vector3): World position used for aiming.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `firingPattern` (Hash): The hash of a firing pattern; 0: the one of the ped.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WaypointPlaybackStartShootingAtCoord(ped, aimPosition, modeSwitch, firingPattern, firingTuning)
```
