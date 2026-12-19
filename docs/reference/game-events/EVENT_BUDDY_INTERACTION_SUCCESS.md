---
name: EVENT_BUDDY_INTERACTION_SUCCESS
kind: game-event
status: experimental
confidence: strong
---

# EVENT_BUDDY_INTERACTION_SUCCESS

An interaction with a companion succeeds.

```lua
AddEventHandler('EVENT_BUDDY_INTERACTION_SUCCESS', function(data) end)
```

## Data

- `companion` (entity handle): Companion involved.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
