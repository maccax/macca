---
name: EVENT_BIKE_PICKUP_FAILURE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_BIKE_PICKUP_FAILURE

Event classified as bike pickup failure.

```lua
AddEventHandler('EVENT_BIKE_PICKUP_FAILURE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
