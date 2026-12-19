---
name: EVENT_INVENTORY_ITEM_REMOVED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_INVENTORY_ITEM_REMOVED

Identifies an item being removed from inventory.

```lua
AddEventHandler('EVENT_INVENTORY_ITEM_REMOVED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
