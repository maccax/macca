---
name: EVENT_SONAR_BLIP_IN_RANGE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_SONAR_BLIP_IN_RANGE

A sonar marker comes into range or moves out of range.

```lua
AddEventHandler('EVENT_SONAR_BLIP_IN_RANGE', function(data) end)
```

## Data

- `inRange` (boolean): True when the marker is in range.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
