---
name: EVENT_NETWORK_PRESENCE_STAT_UPDATE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_NETWORK_PRESENCE_STAT_UPDATE

Event classified as network presence stat update.

```lua
AddEventHandler('EVENT_NETWORK_PRESENCE_STAT_UPDATE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
