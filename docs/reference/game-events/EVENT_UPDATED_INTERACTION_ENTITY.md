---
name: EVENT_UPDATED_INTERACTION_ENTITY
kind: game-event
status: experimental
confidence: strong
---

# EVENT_UPDATED_INTERACTION_ENTITY

Event classified as updated interaction entity.

```lua
AddEventHandler('EVENT_UPDATED_INTERACTION_ENTITY', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
