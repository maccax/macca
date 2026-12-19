---
name: EVENT_SHOT_FIRED_BULLET_IMPACT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SHOT_FIRED_BULLET_IMPACT

A fired bullet hits a surface.

```lua
AddEventHandler('EVENT_SHOT_FIRED_BULLET_IMPACT', function(data) end)
```

## Data

- `relatedEntity` (entity handle): Associated entity if still available.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
