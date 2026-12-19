---
name: EVENT_ENTITY_DAMAGED_BY_PLAYER
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ENTITY_DAMAGED_BY_PLAYER

Reports damage attributed to the player. The record identifies the affected entity.

```lua
AddEventHandler('EVENT_ENTITY_DAMAGED_BY_PLAYER', function(data) end)
```

## Data

- `victim` (entity handle): The entity that was hit.
- `source` (entity handle): The entity that hit it, 0 if there is none.
- `cause` (hash): What caused it, 0 when the game does not say.
- `damage` (number): The health lost, in points.
- `victimType` (integer): 1 for a ped, 2 for a vehicle, 3 for an object.
- `victimPosition` (vector3): Where the victim was.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
