---
name: EVENT_PLAYER_ACTION_TAG_TARGET
kind: game-event
status: experimental
confidence: strong
---

# EVENT_PLAYER_ACTION_TAG_TARGET

A player action tags a target.

```lua
AddEventHandler('EVENT_PLAYER_ACTION_TAG_TARGET', function(data) end)
```

## Data

- `actionTarget` (entity handle): Entity targeted by the action.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
