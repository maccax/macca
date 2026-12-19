---
name: EVENT_SCENARIO_WITHIN_RANGE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SCENARIO_WITHIN_RANGE

Indicates that the scenario range condition is satisfied.

```lua
AddEventHandler('EVENT_SCENARIO_WITHIN_RANGE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
