---
name: EVENT_REGION_CHANGED
kind: game-event
status: stable
confidence: strong
---

# EVENT_REGION_CHANGED

Identifies a region change.

```lua
AddEventHandler('EVENT_REGION_CHANGED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
