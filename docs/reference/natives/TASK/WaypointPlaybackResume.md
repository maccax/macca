---
name: WaypointPlaybackResume
kind: native
category: TASK
status: stable
confidence: strong
---

# WaypointPlaybackResume

Resumes waypoint playback on the ped.

```lua
WaypointPlaybackResume(ped: Ped, optionA: boolean, optionB: integer, optionC: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionB` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.
- `optionC` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WaypointPlaybackResume(PlayerPedId(), true, 0, 0)
```
