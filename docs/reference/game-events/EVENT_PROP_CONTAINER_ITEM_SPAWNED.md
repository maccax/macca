---
name: EVENT_PROP_CONTAINER_ITEM_SPAWNED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PROP_CONTAINER_ITEM_SPAWNED

An item spawns in a container in the scenery.

```lua
AddEventHandler('EVENT_PROP_CONTAINER_ITEM_SPAWNED', function(data) end)
```

## Data

- `spawnedItem` (entity handle): Item that just appeared.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
