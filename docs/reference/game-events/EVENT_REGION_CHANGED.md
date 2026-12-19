---
name: EVENT_REGION_CHANGED
kind: game-event
status: stable
confidence: strong
---

# EVENT_REGION_CHANGED

The game detects entry into a different region or departure from the current one within a region category.

```lua
AddEventHandler('EVENT_REGION_CHANGED', function(data) end)
```

## Data

- `position` (vector3): Event position in the world.
- `previousRegionId` (integer): Previous region identifier for this category.
- `newRegionId` (integer): New region identifier, zero when no region is found.
- `regionType` (integer): Region category used to group the change.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.
