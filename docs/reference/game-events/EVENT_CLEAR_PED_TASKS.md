---
name: EVENT_CLEAR_PED_TASKS
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CLEAR_PED_TASKS

Event classified as clear ped tasks.

```lua
AddEventHandler('EVENT_CLEAR_PED_TASKS', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
