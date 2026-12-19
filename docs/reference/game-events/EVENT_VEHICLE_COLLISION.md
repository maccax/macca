---
name: EVENT_VEHICLE_COLLISION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_VEHICLE_COLLISION

Identifies a vehicle collision.

```lua
AddEventHandler('EVENT_VEHICLE_COLLISION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
