---
name: EVENT_VEHICLE_RACING_CHECKPOINT
kind: game-event
status: stable
confidence: strong
---

# EVENT_VEHICLE_RACING_CHECKPOINT

A vehicle has passed a checkpoint of one of the game's races.

```lua
AddEventHandler('EVENT_VEHICLE_RACING_CHECKPOINT', function(data) end)
```

## Data

- `vehicle` (entity handle): The vehicle.
- `checkpointHash` (hash): Its key in the game data.
- `checkpoint` (integer): Its rank on the track, from 0.
- `lap` (integer): The lap it was on, before this one counts.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
