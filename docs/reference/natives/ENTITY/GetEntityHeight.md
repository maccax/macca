---
name: GetEntityHeight
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# GetEntityHeight

Returns a height at the specified sample point, in world distance units.

```lua
GetEntityHeight(entity: Entity, position: vector3, atTop: boolean, worldSpace: boolean): number
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.
- `atTop` (boolean): Selects a height sampling convention. Interpretation of each switch in isolation remains unconfirmed. Observed values (1).
- `worldSpace` (boolean): Selects a height sampling convention. Interpretation of each switch in isolation remains unconfirmed. Observed values (1).

## Returns

A height at the specified sample point, in world distance units.

## Notes

Experimental client call.
