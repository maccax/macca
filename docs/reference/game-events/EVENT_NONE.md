---
name: EVENT_NONE
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NONE

Reserved value denoting no event.

```lua
AddEventHandler('EVENT_NONE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
