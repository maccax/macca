---
name: EVENT_ITEM_INTERACTION_PLAYER_EVENT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ITEM_INTERACTION_PLAYER_EVENT

The player reaches a reported step while using an item.

```lua
AddEventHandler('EVENT_ITEM_INTERACTION_PLAYER_EVENT', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `eventType` (integer): Kind of notification.
- `itemHash` (hash): Item identifier in the catalog.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
