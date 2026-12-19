---
name: EVENT_ITEM_INTERACTION_PLAYER_PHONE_TRANSITIONING
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ITEM_INTERACTION_PLAYER_PHONE_TRANSITIONING

The player switches between phone usage states.

```lua
AddEventHandler('EVENT_ITEM_INTERACTION_PLAYER_PHONE_TRANSITIONING', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
