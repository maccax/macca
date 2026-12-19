---
name: EVENT_ON_FIRE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ON_FIRE

Identifies an entity catching fire.

```lua
AddEventHandler('EVENT_ON_FIRE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
