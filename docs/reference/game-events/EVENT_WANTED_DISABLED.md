---
name: EVENT_WANTED_DISABLED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_WANTED_DISABLED

Event classified as wanted disabled.

```lua
AddEventHandler('EVENT_WANTED_DISABLED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
