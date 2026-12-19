---
name: EVENT_ACQUAINTANCE_PED_SPOTTED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ACQUAINTANCE_PED_SPOTTED

Event classified as acquaintance ped spotted.

```lua
AddEventHandler('EVENT_ACQUAINTANCE_PED_SPOTTED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
