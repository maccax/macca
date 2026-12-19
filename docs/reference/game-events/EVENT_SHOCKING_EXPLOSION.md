---
name: EVENT_SHOCKING_EXPLOSION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOCKING_EXPLOSION

Identifies a reaction stimulus involving an explosion.

```lua
AddEventHandler('EVENT_SHOCKING_EXPLOSION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
