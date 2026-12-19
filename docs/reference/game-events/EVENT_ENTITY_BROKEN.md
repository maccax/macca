---
name: EVENT_ENTITY_BROKEN
kind: game-event
status: stable
confidence: strong
---

# EVENT_ENTITY_BROKEN

Records an entity breaking. Its data uses the common entity-damage layout.

```lua
AddEventHandler('EVENT_ENTITY_BROKEN', function(data) end)
```

## Data

- `victim` (entity handle): The entity that was hit.
- `source` (entity handle): The entity that hit it, 0 if there is none.
- `cause` (hash): What caused it, 0 when the game does not say.
- `damage` (number): The health lost, in points.
- `victimType` (integer): 1 for a ped, 2 for a vehicle, 3 for an object.
- `victimPosition` (vector3): Where the victim was.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
