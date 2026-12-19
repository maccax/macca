---
name: EVENT_CRIME_REPORTED
kind: game-event
status: stable
confidence: strong
---

# EVENT_CRIME_REPORTED

A crime is reported.

```lua
AddEventHandler('EVENT_CRIME_REPORTED', function(data) end)
```

## Data

- `crimeHash` (hash): Code for the reported crime.
- `crimePed` (entity handle): Character linked to the report, role unconfirmed.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
