---
name: EVENT_NETWORK_PICKUP_RESPAWNED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_NETWORK_PICKUP_RESPAWNED

Identifies a pickup reappearing.

```lua
AddEventHandler('EVENT_NETWORK_PICKUP_RESPAWNED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
