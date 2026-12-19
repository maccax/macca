---
name: EVENT_LOCATION_DISCOVERED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_LOCATION_DISCOVERED

Identifies the discovery of a location.

```lua
AddEventHandler('EVENT_LOCATION_DISCOVERED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
