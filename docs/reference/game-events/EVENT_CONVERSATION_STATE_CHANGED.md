---
name: EVENT_CONVERSATION_STATE_CHANGED
kind: game-event
status: stable
confidence: strong
---

# EVENT_CONVERSATION_STATE_CHANGED

Reports a change in conversation state.

```lua
AddEventHandler('EVENT_CONVERSATION_STATE_CHANGED', function(data) end)
```

## Data

- `conversation` (hash): The conversation, signed like a hash of GetHashKey.
- `state` (integer): Its new state.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
