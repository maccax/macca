---
name: EVENT_SHOCKING_ABANDONED_VEHICLE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOCKING_ABANDONED_VEHICLE

Identifies a reaction stimulus involving an abandoned vehicle.

```lua
AddEventHandler('EVENT_SHOCKING_ABANDONED_VEHICLE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
