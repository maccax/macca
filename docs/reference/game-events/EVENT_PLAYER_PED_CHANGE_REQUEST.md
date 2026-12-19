---
name: EVENT_PLAYER_PED_CHANGE_REQUEST
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PLAYER_PED_CHANGE_REQUEST

Event classified as player ped change request.

```lua
AddEventHandler('EVENT_PLAYER_PED_CHANGE_REQUEST', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
