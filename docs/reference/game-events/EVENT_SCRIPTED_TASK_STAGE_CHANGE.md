---
name: EVENT_SCRIPTED_TASK_STAGE_CHANGE
kind: game-event
status: experimental
confidence: verified
---

# EVENT_SCRIPTED_TASK_STAGE_CHANGE

A character's task moves to a different stage.

```lua
AddEventHandler('EVENT_SCRIPTED_TASK_STAGE_CHANGE', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `taskId` (integer): Character task identifier.
- `stage` (integer): New task stage number.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
