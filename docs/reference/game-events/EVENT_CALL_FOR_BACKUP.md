---
name: EVENT_CALL_FOR_BACKUP
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CALL_FOR_BACKUP

Identifies a call for backup.

```lua
AddEventHandler('EVENT_CALL_FOR_BACKUP', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
