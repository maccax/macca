---
name: EVENT_SHOT_FIRED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOT_FIRED

Identifies a shot being fired.

```lua
AddEventHandler('EVENT_SHOT_FIRED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
