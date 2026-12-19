---
name: EVENT_ENTITY_SCRIPTED_INTERACTION_REGISTERED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ENTITY_SCRIPTED_INTERACTION_REGISTERED

An interaction is registered for an entity. It may not have started yet.

```lua
AddEventHandler('EVENT_ENTITY_SCRIPTED_INTERACTION_REGISTERED', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
