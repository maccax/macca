---
name: WaypointPlaybackResume
kind: native
category: TASK
status: stable
confidence: strong
---

# WaypointPlaybackResume

Resumes playback. An index of -1 keeps the current point. Other indices are clamped to the available points, starting at zero.

```lua
WaypointPlaybackResume(ped: Ped, optionA: boolean, waypointIndex: integer, optionC: integer = 0): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `waypointIndex` (integer): The point to resume from, starting at 0; -1: the current one.
- `optionC` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WaypointPlaybackResume(ped, optionA, waypointIndex, optionC)
```
