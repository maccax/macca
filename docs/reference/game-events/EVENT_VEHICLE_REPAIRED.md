---
name: EVENT_VEHICLE_REPAIRED
kind: game-event
status: experimental
confidence: verified
---

# EVENT_VEHICLE_REPAIRED

A vehicle repair is reported.

```lua
AddEventHandler('EVENT_VEHICLE_REPAIRED', function(data) end)
```

## Data

- `vehicle` (entity handle): Vehicle involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
