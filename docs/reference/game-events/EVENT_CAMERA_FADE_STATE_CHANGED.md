---
name: EVENT_CAMERA_FADE_STATE_CHANGED
kind: game-event
status: stable
confidence: strong
---

# EVENT_CAMERA_FADE_STATE_CHANGED

Reports a camera fade state change and carries the new state.

```lua
AddEventHandler('EVENT_CAMERA_FADE_STATE_CHANGED', function(data) end)
```

## Data

- `newState` (integer): Updated state value, emitted when it changes.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
