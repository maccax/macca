---
name: EVENT_PICKUP_LIGHT_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PICKUP_LIGHT_CHANGED

Event classified as pickup light changed.

```lua
AddEventHandler('EVENT_PICKUP_LIGHT_CHANGED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
