---
name: EVENT_ENTITY_DESTROYED
kind: game-event
status: stable
confidence: strong
---

# EVENT_ENTITY_DESTROYED

Records entity destruction. The health path emits it when health reaches zero.

```lua
AddEventHandler('EVENT_ENTITY_DESTROYED', function(data) end)
```

## Data

- `victim` (entity handle): The entity that was hit.
- `source` (entity handle): The entity that hit it, 0 if there is none.
- `cause` (hash): What caused it, 0 when the game does not say.
- `damage` (number): The health lost, in points.
- `victimType` (integer): 1 for a ped, 2 for a vehicle, 3 for an object.
- `victimPosition` (vector3): Where the victim was.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
