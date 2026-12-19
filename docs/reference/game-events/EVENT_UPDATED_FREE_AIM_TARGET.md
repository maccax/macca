---
name: EVENT_UPDATED_FREE_AIM_TARGET
kind: game-event
status: experimental
confidence: verified
---

# EVENT_UPDATED_FREE_AIM_TARGET

The free-aim target is updated, including when the target is lost.

```lua
AddEventHandler('EVENT_UPDATED_FREE_AIM_TARGET', function(data) end)
```

## Data

- `target` (entity handle): Target of the action.
- `hasTarget` (boolean): True when an entity is targeted.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
