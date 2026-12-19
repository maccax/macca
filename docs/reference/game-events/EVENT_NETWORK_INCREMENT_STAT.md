---
name: EVENT_NETWORK_INCREMENT_STAT
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_INCREMENT_STAT

Event classified as network increment stat.

```lua
AddEventHandler('EVENT_NETWORK_INCREMENT_STAT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
