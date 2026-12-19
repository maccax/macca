---
name: EVENT_ITEM_PROMPT_INFO_REQUEST
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ITEM_PROMPT_INFO_REQUEST

The game requests prompt information for an item.

```lua
AddEventHandler('EVENT_ITEM_PROMPT_INFO_REQUEST', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `itemOrBundle` (hash): Item or bundle identifier.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
