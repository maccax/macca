---
name: EVENT_VEHICLE_RACING_LAP
kind: game-event
status: stable
confidence: strong
---

# EVENT_VEHICLE_RACING_LAP

A vehicle has finished a lap of one of the game's races.

```lua
AddEventHandler('EVENT_VEHICLE_RACING_LAP', function(data) end)
```

## Data

- `vehicle` (entity handle): The vehicle.
- `lap` (integer): The lap it was on, before this one counts.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
