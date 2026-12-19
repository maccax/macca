---
name: EVENT_REVIVE_ENTITY
kind: game-event
status: experimental
confidence: strong
---

# EVENT_REVIVE_ENTITY

An entity is revived.

```lua
AddEventHandler('EVENT_REVIVE_ENTITY', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `otherPed` (entity handle): Other character involved, if available.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
