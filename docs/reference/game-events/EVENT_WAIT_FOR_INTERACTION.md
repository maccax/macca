---
name: EVENT_WAIT_FOR_INTERACTION
kind: game-event
status: experimental
confidence: probable
---

# EVENT_WAIT_FOR_INTERACTION

Event classified as wait for interaction.

```lua
AddEventHandler('EVENT_WAIT_FOR_INTERACTION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
