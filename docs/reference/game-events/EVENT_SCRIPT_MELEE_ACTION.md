---
name: EVENT_SCRIPT_MELEE_ACTION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SCRIPT_MELEE_ACTION

A melee action is reported.

```lua
AddEventHandler('EVENT_SCRIPT_MELEE_ACTION', function(data) end)
```

## Data

- `attacker` (entity handle): Character performing the melee action.
- `meleeTarget` (entity handle): Target character or object, whether damaged or not.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
