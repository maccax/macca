---
name: WaypointPlaybackGetIsPaused
kind: native
category: TASK
status: stable
confidence: strong
---

# WaypointPlaybackGetIsPaused

Checks whether the ped's waypoint playback is paused.

```lua
WaypointPlaybackGetIsPaused(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped's waypoint playback is paused, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(WaypointPlaybackGetIsPaused(PlayerPedId()))
```
