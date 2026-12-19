---
name: EVENT_VEHICLE_RACING
kind: game-event
status: stable
confidence: strong
---

# EVENT_VEHICLE_RACING

A vehicle has moved on in one of the game's races.

```lua
AddEventHandler('EVENT_VEHICLE_RACING', function(data) end)
```

## Data

- `kind` (integer): 0 for a checkpoint, 1 for a lap, 2 for a change of target.
- `vehicle` (entity handle): The vehicle.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
