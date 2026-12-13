---
name: HasEntityClearLosToCoord
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# HasEntityClearLosToCoord

Tests whether there is a clear line of sight from the entity to the world point.

```lua
HasEntityClearLosToCoord(source: Entity, position: vector3, losOptionA: boolean, losOptionB: boolean): boolean
```

## Parameters

- `source` (Entity): Handle of the entity at the start of the sight line.
- `position` (vector3): World position in metres, ordered x, y, z.
- `losOptionA` (boolean): False adds filter bit 24 to the sight query. The affected obstruction class is unconfirmed. Observed values (1).
- `losOptionB` (boolean): True adds filter bit 29 to the sight query. The affected obstruction class is unconfirmed. Observed values (1).

## Returns

True if there is a clear line of sight from the entity to the world point.

## Notes

Experimental client call.
