---
name: EVENT_WEAPON_STATE_CHANGED
kind: game-event
status: stable
confidence: strong
---

# EVENT_WEAPON_STATE_CHANGED

Event classified as weapon state changed.

```lua
AddEventHandler('EVENT_WEAPON_STATE_CHANGED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
