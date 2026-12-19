---
name: EVENT_ENTITY_INTERACTION_COMPLETE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ENTITY_INTERACTION_COMPLETE

An interaction with an entity ends.

```lua
AddEventHandler('EVENT_ENTITY_INTERACTION_COMPLETE', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `interactionHash` (hash): Interaction identifier.
- `interactionType` (integer): Interaction category.
- `relatedEntity` (entity handle): Associated entity if still available.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
