---
name: EVENT_HORSE_BROKEN
kind: game-event
status: experimental
confidence: strong
---

# EVENT_HORSE_BROKEN

Event classified as horse broken.

```lua
AddEventHandler('EVENT_HORSE_BROKEN', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
