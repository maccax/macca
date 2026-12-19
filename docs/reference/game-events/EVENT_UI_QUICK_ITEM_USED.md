---
name: EVENT_UI_QUICK_ITEM_USED
kind: game-event
status: experimental
confidence: guess
---

# EVENT_UI_QUICK_ITEM_USED

Identifies use of a quick item in the interface.

```lua
AddEventHandler('EVENT_UI_QUICK_ITEM_USED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
