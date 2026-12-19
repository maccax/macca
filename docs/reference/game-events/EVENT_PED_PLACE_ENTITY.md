---
name: EVENT_PED_PLACE_ENTITY
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PED_PLACE_ENTITY

A character puts an entity down.

```lua
AddEventHandler('EVENT_PED_PLACE_ENTITY', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `placedEntity` (entity handle): Entity placed by the character.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
