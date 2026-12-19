---
name: EVENT_CRIME_REPORTED
kind: game-event
status: stable
confidence: strong
---

# EVENT_CRIME_REPORTED

Identifies a crime being reported.

```lua
AddEventHandler('EVENT_CRIME_REPORTED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
