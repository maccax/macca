---
name: EVENT_CLIMB_ENDED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CLIMB_ENDED

Identifies the end of a climb.

```lua
AddEventHandler('EVENT_CLIMB_ENDED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
