---
name: EVENT_PLAYER_HAT_KNOCKED_OFF
kind: game-event
status: experimental
confidence: probable
---

# EVENT_PLAYER_HAT_KNOCKED_OFF

Event classified as player hat knocked off.

```lua
AddEventHandler('EVENT_PLAYER_HAT_KNOCKED_OFF', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
