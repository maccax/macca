---
name: EVENT_ENGINE_BAIL_TO_NULL_MODE
kind: game-event
status: experimental
confidence: guess
---

# EVENT_ENGINE_BAIL_TO_NULL_MODE

Identifies an engine transition to null mode. The trigger is unresolved.

```lua
AddEventHandler('EVENT_ENGINE_BAIL_TO_NULL_MODE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
