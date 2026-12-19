---
name: EVENT_RAGE_SCRIPT_THREAD_STATE_CHANGE
kind: game-event
status: stable
confidence: verified
---

# EVENT_RAGE_SCRIPT_THREAD_STATE_CHANGE

An execution thread changes state.

```lua
AddEventHandler('EVENT_RAGE_SCRIPT_THREAD_STATE_CHANGE', function(data) end)
```

## Data

- `threadId` (integer): Identifier of the thread that changed state.
- `isRunning` (boolean): True on start and false on stop.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
