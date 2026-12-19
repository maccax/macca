---
name: EVENT_RAGE_SCRIPT_THREAD_STATE_CHANGE
kind: game-event
status: stable
confidence: strong
---

# EVENT_RAGE_SCRIPT_THREAD_STATE_CHANGE

Reports a script thread changing state.

```lua
AddEventHandler('EVENT_RAGE_SCRIPT_THREAD_STATE_CHANGE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
