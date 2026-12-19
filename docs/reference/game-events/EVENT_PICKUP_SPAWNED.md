---
name: EVENT_PICKUP_SPAWNED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PICKUP_SPAWNED

Event classified as pickup spawned.

```lua
AddEventHandler('EVENT_PICKUP_SPAWNED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
