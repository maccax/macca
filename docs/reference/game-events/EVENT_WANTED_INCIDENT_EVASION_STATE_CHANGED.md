---
name: EVENT_WANTED_INCIDENT_EVASION_STATE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_WANTED_INCIDENT_EVASION_STATE_CHANGED

The evasion state of a wanted incident changes.

```lua
AddEventHandler('EVENT_WANTED_INCIDENT_EVASION_STATE_CHANGED', function(data) end)
```

## Data

- `entity` (entity handle): Entity involved.
- `incidentId` (integer): Identifier linking the start and end.
- `evasionState` (integer): New evasion state for the incident.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
