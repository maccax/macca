---
name: EVENT_SHOCKING_INJURED_PED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOCKING_INJURED_PED

Identifies a reaction stimulus involving an injured ped.

```lua
AddEventHandler('EVENT_SHOCKING_INJURED_PED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
