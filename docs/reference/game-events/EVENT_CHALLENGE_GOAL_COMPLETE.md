---
name: EVENT_CHALLENGE_GOAL_COMPLETE
kind: game-event
status: stable
confidence: strong
---

# EVENT_CHALLENGE_GOAL_COMPLETE

Event classified as challenge goal complete.

```lua
AddEventHandler('EVENT_CHALLENGE_GOAL_COMPLETE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
