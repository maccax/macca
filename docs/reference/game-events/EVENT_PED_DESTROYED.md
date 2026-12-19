---
name: EVENT_PED_DESTROYED
kind: game-event
status: experimental
confidence: verified
---

# EVENT_PED_DESTROYED

Reports ped removal in the local world.

```lua
AddEventHandler('EVENT_PED_DESTROYED', function(data) end)
```

## Data

- `ped` (entity handle): The entity. It may already be gone.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
