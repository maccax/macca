---
name: EVENT_DOOR_INTERACTION_TASK
kind: game-event
status: experimental
confidence: strong
---

# EVENT_DOOR_INTERACTION_TASK

A task to operate a door is issued.

```lua
AddEventHandler('EVENT_DOOR_INTERACTION_TASK', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `door` (entity handle): Door being used.
- `actionType` (integer): Kind of action performed.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
