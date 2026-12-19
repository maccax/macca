---
name: EVENT_SCRIPT_MELEE_ACTION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SCRIPT_MELEE_ACTION

Identifies a scripted melee action.

```lua
AddEventHandler('EVENT_SCRIPT_MELEE_ACTION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
