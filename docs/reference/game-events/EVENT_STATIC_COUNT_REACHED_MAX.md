---
name: EVENT_STATIC_COUNT_REACHED_MAX
kind: game-event
status: experimental
confidence: strong
---

# EVENT_STATIC_COUNT_REACHED_MAX

Event classified as static count reached max.

```lua
AddEventHandler('EVENT_STATIC_COUNT_REACHED_MAX', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
