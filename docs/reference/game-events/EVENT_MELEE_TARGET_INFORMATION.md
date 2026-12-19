---
name: EVENT_MELEE_TARGET_INFORMATION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_MELEE_TARGET_INFORMATION

Event classified as melee target information.

```lua
AddEventHandler('EVENT_MELEE_TARGET_INFORMATION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
