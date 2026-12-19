---
name: EVENT_NETWORK_SESSION_MERGE_END
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_SESSION_MERGE_END

Identifies completion of a session merge.

```lua
AddEventHandler('EVENT_NETWORK_SESSION_MERGE_END', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
