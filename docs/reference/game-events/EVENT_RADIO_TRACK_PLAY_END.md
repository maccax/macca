---
name: EVENT_RADIO_TRACK_PLAY_END
kind: game-event
status: stable
confidence: strong
---

# EVENT_RADIO_TRACK_PLAY_END

Identifies the end of a radio track.

```lua
AddEventHandler('EVENT_RADIO_TRACK_PLAY_END', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
