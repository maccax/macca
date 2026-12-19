---
name: EVENT_CHALLENGE_REWARD
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CHALLENGE_REWARD

Event classified as challenge reward.

```lua
AddEventHandler('EVENT_CHALLENGE_REWARD', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
