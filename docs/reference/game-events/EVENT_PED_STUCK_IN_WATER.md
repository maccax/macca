---
name: EVENT_PED_STUCK_IN_WATER
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PED_STUCK_IN_WATER

Event classified as ped stuck in water.

```lua
AddEventHandler('EVENT_PED_STUCK_IN_WATER', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
