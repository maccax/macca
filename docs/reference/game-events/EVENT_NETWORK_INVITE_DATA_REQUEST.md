---
name: EVENT_NETWORK_INVITE_DATA_REQUEST
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_INVITE_DATA_REQUEST

Event classified as network invite data request.

```lua
AddEventHandler('EVENT_NETWORK_INVITE_DATA_REQUEST', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
