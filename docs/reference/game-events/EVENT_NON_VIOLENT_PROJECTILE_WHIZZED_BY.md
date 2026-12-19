---
name: EVENT_NON_VIOLENT_PROJECTILE_WHIZZED_BY
kind: game-event
status: experimental
confidence: strong
---

# EVENT_NON_VIOLENT_PROJECTILE_WHIZZED_BY

A projectile classified as nonviolent passes nearby.

```lua
AddEventHandler('EVENT_NON_VIOLENT_PROJECTILE_WHIZZED_BY', function(data) end)
```

## Data

- `relatedEntity` (entity handle): Associated entity if still available.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
