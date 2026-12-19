---
name: EVENT_ANIMAL_DETECTED_TRAIN
kind: game-event
status: experimental
confidence: strong
---

# EVENT_ANIMAL_DETECTED_TRAIN

Event classified as animal detected train.

```lua
AddEventHandler('EVENT_ANIMAL_DETECTED_TRAIN', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
