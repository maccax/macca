---
name: EVENT_CORPSE_DAMAGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CORPSE_DAMAGED

Event classified as corpse damaged.

```lua
AddEventHandler('EVENT_CORPSE_DAMAGED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
