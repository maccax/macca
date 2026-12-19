---
name: EVENT_ENTITY_EXPLOSION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ENTITY_EXPLOSION

Reports an explosion involving entity references.

```lua
AddEventHandler('EVENT_ENTITY_EXPLOSION', function(data) end)
```

## Data

- `explosionCode` (integer): 32-bit code derived from the explosion descriptor.
- `position` (vector3): Position supplied by the producer.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
