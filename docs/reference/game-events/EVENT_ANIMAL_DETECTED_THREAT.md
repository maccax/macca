---
name: EVENT_ANIMAL_DETECTED_THREAT
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ANIMAL_DETECTED_THREAT

Event classified as animal detected threat.

```lua
AddEventHandler('EVENT_ANIMAL_DETECTED_THREAT', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
