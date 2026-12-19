---
name: EVENT_INCIDENT_STARTED
kind: game-event
status: stable
confidence: strong
---

# EVENT_INCIDENT_STARTED

The game starts an incident involving an entity.

```lua
AddEventHandler('EVENT_INCIDENT_STARTED', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `incidentType` (integer): Incident category.
- `position` (vector3): Event position in the world.
- `incidentId` (integer): Identifier linking the start and end.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
