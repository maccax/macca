---
name: EVENT_CRIME_CONFIRMED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CRIME_CONFIRMED

Identifies confirmation of a crime.

```lua
AddEventHandler('EVENT_CRIME_CONFIRMED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
