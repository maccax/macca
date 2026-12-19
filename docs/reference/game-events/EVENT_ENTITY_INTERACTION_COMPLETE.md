---
name: EVENT_ENTITY_INTERACTION_COMPLETE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ENTITY_INTERACTION_COMPLETE

Reports completion of an entity interaction.

```lua
AddEventHandler('EVENT_ENTITY_INTERACTION_COMPLETE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
