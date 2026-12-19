---
name: EVENT_SCENARIO_DESTROY_PROP
kind: game-event
status: experimental
confidence: probable
---

# EVENT_SCENARIO_DESTROY_PROP

Identifies a scenario prop destruction event.

```lua
AddEventHandler('EVENT_SCENARIO_DESTROY_PROP', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
