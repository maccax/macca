---
name: EVENT_SCENARIO_ENTERING
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SCENARIO_ENTERING

Reports an entity entering a scenario.

```lua
AddEventHandler('EVENT_SCENARIO_ENTERING', function(data) end)
```

## Data

- `entity` (entity handle): Entity reference encoded by the producer.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
