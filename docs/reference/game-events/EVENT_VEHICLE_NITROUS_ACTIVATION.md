---
name: EVENT_VEHICLE_NITROUS_ACTIVATION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_NITROUS_ACTIVATION

A vehicle has used its nitrous.

```lua
AddEventHandler('EVENT_VEHICLE_NITROUS_ACTIVATION', function(data) end)
```

## Data

- `vehicle` (entity handle): The vehicle.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
