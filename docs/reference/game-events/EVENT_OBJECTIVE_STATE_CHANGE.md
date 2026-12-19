---
name: EVENT_OBJECTIVE_STATE_CHANGE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_OBJECTIVE_STATE_CHANGE

An objective associated with a character changes state.

```lua
AddEventHandler('EVENT_OBJECTIVE_STATE_CHANGE', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
