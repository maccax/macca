---
name: EVENT_NETWORK_SCRIPT_EVENT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_NETWORK_SCRIPT_EVENT

An envelope carries submitted event data. Its layout depends on the submitted type.

```lua
AddEventHandler('EVENT_NETWORK_SCRIPT_EVENT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
