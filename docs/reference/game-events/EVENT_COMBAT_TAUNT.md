---
name: EVENT_COMBAT_TAUNT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_COMBAT_TAUNT

Event classified as combat taunt.

```lua
AddEventHandler('EVENT_COMBAT_TAUNT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
