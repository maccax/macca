---
name: EVENT_NETWORK_SESSION_LEAVE
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_SESSION_LEAVE

Identifies session departure.

```lua
AddEventHandler('EVENT_NETWORK_SESSION_LEAVE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
