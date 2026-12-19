---
name: EVENT_LOOT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_LOOT

A character searches a target for loot.

```lua
AddEventHandler('EVENT_LOOT', function(data) end)
```

## Data

- `looter` (entity handle): Character searching for loot.
- `target` (entity handle): Target of the action.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
