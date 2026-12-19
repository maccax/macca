---
name: EVENT_MOUNT_DAMAGED_BY_PLAYER
kind: game-event
status: experimental
confidence: probable
---

# EVENT_MOUNT_DAMAGED_BY_PLAYER

Event classified as mount damaged by player.

```lua
AddEventHandler('EVENT_MOUNT_DAMAGED_BY_PLAYER', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
