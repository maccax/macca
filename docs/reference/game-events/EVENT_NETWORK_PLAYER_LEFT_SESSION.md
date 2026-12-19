---
name: EVENT_NETWORK_PLAYER_LEFT_SESSION
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_PLAYER_LEFT_SESSION

Identifies a player leaving the session.

```lua
AddEventHandler('EVENT_NETWORK_PLAYER_LEFT_SESSION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
