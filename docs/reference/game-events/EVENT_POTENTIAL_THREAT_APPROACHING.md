---
name: EVENT_POTENTIAL_THREAT_APPROACHING
kind: game-event
status: experimental
confidence: probable
---

# EVENT_POTENTIAL_THREAT_APPROACHING

Event classified as potential threat approaching.

```lua
AddEventHandler('EVENT_POTENTIAL_THREAT_APPROACHING', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
