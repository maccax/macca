---
name: EVENT_STUNT_JUMP
kind: game-event
status: experimental
confidence: strong
---

# EVENT_STUNT_JUMP

Identifies a stunt jump.

```lua
AddEventHandler('EVENT_STUNT_JUMP', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
