---
name: WaypointPlaybackPause
kind: native
category: TASK
status: stable
confidence: strong
---

# WaypointPlaybackPause

Pauses waypoint playback on the ped.

```lua
WaypointPlaybackPause(ped: Ped, optionA: boolean = false, optionB: boolean = false, optionC: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionC` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WaypointPlaybackPause(PlayerPedId(), true, true, true)
```
