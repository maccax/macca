---
name: EVENT_VEHICLE_STUCK
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_STUCK

The game detects a stuck vehicle.

```lua
AddEventHandler('EVENT_VEHICLE_STUCK', function(data) end)
```

## Data

- `vehicle` (entity handle): Vehicle involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
