---
name: EVENT_CLIMB_NAVMESH_ON_ROUTE
kind: game-event
status: experimental
confidence: probable
---

# EVENT_CLIMB_NAVMESH_ON_ROUTE

Event classified as climb navmesh on route.

```lua
AddEventHandler('EVENT_CLIMB_NAVMESH_ON_ROUTE', function(data) end)
```

## Data

`data` is an empty table: nothing in it is understood yet.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
