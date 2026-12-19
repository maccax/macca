---
name: EVENT_NETWORK_FRIEND_STATUS_UPDATED
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_FRIEND_STATUS_UPDATED

Identifies a change in friend status.

```lua
AddEventHandler('EVENT_NETWORK_FRIEND_STATUS_UPDATED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
