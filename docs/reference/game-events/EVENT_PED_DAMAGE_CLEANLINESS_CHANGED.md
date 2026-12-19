---
name: EVENT_PED_DAMAGE_CLEANLINESS_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PED_DAMAGE_CLEANLINESS_CHANGED

The cleanliness state of damage marks on a character changes.

```lua
AddEventHandler('EVENT_PED_DAMAGE_CLEANLINESS_CHANGED', function(data) end)
```

## Data

- `ped` (entity handle): Character involved.
- `relatedEntity` (entity handle): Associated entity if still available.
- `previousCleanliness` (integer): Previous damage cleanliness state.
- `newCleanliness` (integer): New damage cleanliness state.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
