---
name: EVENT_STAT_VALUE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_STAT_VALUE_CHANGED

Reports a statistic changing value.

```lua
AddEventHandler('EVENT_STAT_VALUE_CHANGED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
