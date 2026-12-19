---
name: EVENT_UPDATED_INTERACTION_ENTITY
kind: game-event
status: experimental
confidence: strong
---

# EVENT_UPDATED_INTERACTION_ENTITY

The game updates the entity selected for an interaction.

```lua
AddEventHandler('EVENT_UPDATED_INTERACTION_ENTITY', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
