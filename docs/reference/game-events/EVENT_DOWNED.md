---
name: EVENT_DOWNED
kind: game-event
status: experimental
confidence: probable
---

# EVENT_DOWNED

Event identifier in group 0. Its gameplay trigger is unresolved.

```lua
AddEventHandler('EVENT_DOWNED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
