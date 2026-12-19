---
name: EVENT_SPORTS_STATE_CHANGED
kind: game-event
status: experimental
confidence: verified
---

# EVENT_SPORTS_STATE_CHANGED

A character changes stage in a sport.

```lua
AddEventHandler('EVENT_SPORTS_STATE_CHANGED', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `previousState` (integer): State before the change.
- `newState` (integer): State after the change.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
