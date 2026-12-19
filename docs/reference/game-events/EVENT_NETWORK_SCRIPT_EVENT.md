---
name: EVENT_NETWORK_SCRIPT_EVENT
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_SCRIPT_EVENT

Carries script-defined event data. Its layout depends on the sender.

```lua
AddEventHandler('EVENT_NETWORK_SCRIPT_EVENT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
