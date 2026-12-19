---
name: EVENT_OBJECT_INTERACTION
kind: game-event
status: experimental
confidence: probable
---

# EVENT_OBJECT_INTERACTION

Event classified as object interaction.

```lua
AddEventHandler('EVENT_OBJECT_INTERACTION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
