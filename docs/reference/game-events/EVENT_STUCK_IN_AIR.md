---
name: EVENT_STUCK_IN_AIR
kind: game-event
status: experimental
confidence: strong
---

# EVENT_STUCK_IN_AIR

Event classified as stuck in air.

```lua
AddEventHandler('EVENT_STUCK_IN_AIR', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
