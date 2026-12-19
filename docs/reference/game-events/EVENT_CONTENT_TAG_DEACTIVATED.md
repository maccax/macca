---
name: EVENT_CONTENT_TAG_DEACTIVATED
kind: game-event
status: experimental
confidence: strong
---

# EVENT_CONTENT_TAG_DEACTIVATED

A content tag is deactivated.

```lua
AddEventHandler('EVENT_CONTENT_TAG_DEACTIVATED', function(data) end)
```

## Data

- `contentTag` (hash): Tag identifying the content.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
