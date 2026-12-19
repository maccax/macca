---
name: EVENT_NETWORK_PLAYER_JOIN_SCRIPT
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_PLAYER_JOIN_SCRIPT

Identifies a player joining a network script.

```lua
AddEventHandler('EVENT_NETWORK_PLAYER_JOIN_SCRIPT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
