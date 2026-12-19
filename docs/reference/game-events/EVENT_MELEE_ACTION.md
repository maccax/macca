---
name: EVENT_MELEE_ACTION
kind: game-event
status: experimental
confidence: probable
---

# EVENT_MELEE_ACTION

Event classified as melee action.

```lua
AddEventHandler('EVENT_MELEE_ACTION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
