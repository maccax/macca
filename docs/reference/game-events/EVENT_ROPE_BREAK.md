---
name: EVENT_ROPE_BREAK
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ROPE_BREAK

Identifies a rope breaking.

```lua
AddEventHandler('EVENT_ROPE_BREAK', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
