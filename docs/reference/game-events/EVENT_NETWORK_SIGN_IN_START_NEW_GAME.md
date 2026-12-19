---
name: EVENT_NETWORK_SIGN_IN_START_NEW_GAME
kind: game-event
status: experimental
confidence: probable
---

# EVENT_NETWORK_SIGN_IN_START_NEW_GAME

Event classified as network sign in start new game.

```lua
AddEventHandler('EVENT_NETWORK_SIGN_IN_START_NEW_GAME', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
