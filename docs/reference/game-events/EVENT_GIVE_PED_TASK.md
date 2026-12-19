---
name: EVENT_GIVE_PED_TASK
kind: game-event
status: experimental
confidence: probable
---

# EVENT_GIVE_PED_TASK

Event classified as give ped task.

```lua
AddEventHandler('EVENT_GIVE_PED_TASK', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
