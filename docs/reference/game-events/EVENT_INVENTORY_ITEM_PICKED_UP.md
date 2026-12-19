---
name: EVENT_INVENTORY_ITEM_PICKED_UP
kind: game-event
status: experimental
confidence: strong
---

# EVENT_INVENTORY_ITEM_PICKED_UP

Identifies an inventory item being picked up.

```lua
AddEventHandler('EVENT_INVENTORY_ITEM_PICKED_UP', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
