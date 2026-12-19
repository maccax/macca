---
name: EVENT_INCIDENT_ENDED
kind: game-event
status: stable
confidence: strong
---

# EVENT_INCIDENT_ENDED

The game closes an incident.

```lua
AddEventHandler('EVENT_INCIDENT_ENDED', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `incidentType` (integer): Incident category.
- `position` (vector3): Event position in the world.
- `incidentId` (integer): Identifier linking the start and end.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
