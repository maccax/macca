---
name: EVENT_NETWORK_ATTEMPT_HOST_MIGRATION
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_ATTEMPT_HOST_MIGRATION

Identifies an attempted host migration.

```lua
AddEventHandler('EVENT_NETWORK_ATTEMPT_HOST_MIGRATION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
