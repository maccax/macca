---
name: EVENT_NETWORK_SIGN_IN_STATE_CHANGED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_NETWORK_SIGN_IN_STATE_CHANGED

Event classified as network sign in state changed.

```lua
AddEventHandler('EVENT_NETWORK_SIGN_IN_STATE_CHANGED', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
