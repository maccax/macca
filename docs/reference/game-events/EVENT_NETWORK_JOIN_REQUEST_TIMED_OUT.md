---
name: EVENT_NETWORK_JOIN_REQUEST_TIMED_OUT
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_JOIN_REQUEST_TIMED_OUT

Identifies a join request timing out.

```lua
AddEventHandler('EVENT_NETWORK_JOIN_REQUEST_TIMED_OUT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
