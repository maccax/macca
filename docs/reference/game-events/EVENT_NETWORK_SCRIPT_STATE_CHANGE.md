---
name: EVENT_NETWORK_SCRIPT_STATE_CHANGE
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_SCRIPT_STATE_CHANGE

Identifies a network script changing state.

```lua
AddEventHandler('EVENT_NETWORK_SCRIPT_STATE_CHANGE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
