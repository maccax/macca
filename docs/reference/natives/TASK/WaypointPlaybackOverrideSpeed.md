---
name: WaypointPlaybackOverrideSpeed
kind: native
category: TASK
status: stable
confidence: verified
---

# WaypointPlaybackOverrideSpeed

Overrides the ped's speed during waypoint playback.

```lua
WaypointPlaybackOverrideSpeed(ped: Ped, speed: number, optionA: boolean, blend: number, optionB: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `blend` (number): Blend setting for the transition. The scale depends on the task. Seen in the game: -1.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WaypointPlaybackOverrideSpeed(PlayerPedId(), 1.0, true, 1.0, true)
```
