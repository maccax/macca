---
name: EVENT_SHOCKING_PED_FALLING
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOCKING_PED_FALLING

Identifies a reaction stimulus involving a ped falling.

```lua
AddEventHandler('EVENT_SHOCKING_PED_FALLING', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
