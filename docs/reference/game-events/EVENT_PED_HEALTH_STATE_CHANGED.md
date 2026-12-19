---
name: EVENT_PED_HEALTH_STATE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PED_HEALTH_STATE_CHANGED

Reports a change in the ped's health state. The state codes are distinct from health points.

```lua
AddEventHandler('EVENT_PED_HEALTH_STATE_CHANGED', function(data) end)
```

## Data

- `ped` (entity handle): Ped associated with the change.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
