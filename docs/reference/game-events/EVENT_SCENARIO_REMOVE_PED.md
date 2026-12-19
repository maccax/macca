---
name: EVENT_SCENARIO_REMOVE_PED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SCENARIO_REMOVE_PED

Reports a ped being removed from a scenario.

```lua
AddEventHandler('EVENT_SCENARIO_REMOVE_PED', function(data) end)
```

## Data

- `entity` (entity handle): Entity reference encoded by the producer.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
