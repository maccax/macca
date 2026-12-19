---
name: EVENT_ITEM_DROPPED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ITEM_DROPPED

Identifies an item being dropped.

```lua
AddEventHandler('EVENT_ITEM_DROPPED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
