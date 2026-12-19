---
name: EVENT_NETWORK_PICKUP_COLLECTION_FAILED
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_PICKUP_COLLECTION_FAILED

Identifies a failed pickup collection.

```lua
AddEventHandler('EVENT_NETWORK_PICKUP_COLLECTION_FAILED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
