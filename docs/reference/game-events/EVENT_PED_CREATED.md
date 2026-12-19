---
name: EVENT_PED_CREATED
kind: game-event
status: stable
confidence: verified
---

# EVENT_PED_CREATED

Reports ped creation in the local world.

```lua
AddEventHandler('EVENT_PED_CREATED', function(data) end)
```

## Data

- `ped` (entity handle): The entity. It may already be gone.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
