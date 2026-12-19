---
name: EVENT_CHALLENGE_GOAL_COMPLETE
kind: game-event
status: stable
confidence: strong
---

# EVENT_CHALLENGE_GOAL_COMPLETE

A challenge goal is met.

```lua
AddEventHandler('EVENT_CHALLENGE_GOAL_COMPLETE', function(data) end)
```

## Data

- `goalId` (integer): Completed challenge goal.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
