---
name: EVENT_ENTITY_INTERACTION_EVENT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ENTITY_INTERACTION_EVENT

The game reports a step in an entity interaction.

```lua
AddEventHandler('EVENT_ENTITY_INTERACTION_EVENT', function(data) end)
```

## Data

- `eventType` (integer): Kind of notification.
- `entity` (entity handle): Entity involved.
- `interactionHash` (hash): Interaction identifier.
- `interactionType` (integer): Interaction category.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
