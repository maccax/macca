---
name: EVENT_CAMERA_SCRIPT_INSPECTION
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CAMERA_SCRIPT_INSPECTION

Reports the inspection state of a scripted camera.

```lua
AddEventHandler('EVENT_CAMERA_SCRIPT_INSPECTION', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
