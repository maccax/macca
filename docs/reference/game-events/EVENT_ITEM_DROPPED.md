---
name: EVENT_ITEM_DROPPED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ITEM_DROPPED

An item is dropped into the world.

```lua
AddEventHandler('EVENT_ITEM_DROPPED', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `droppedObject` (entity handle): Object dropped.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
