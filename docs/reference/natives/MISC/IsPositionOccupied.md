---
name: IsPositionOccupied
kind: native
category: MISC
status: experimental
confidence: probable
---

# IsPositionOccupied

Tests occupancy around a point using object-class filters and an entity exclusion.

```lua
IsPositionOccupied(position: vector3, radius: number, filterA: boolean, checkVehicles: boolean, checkPeds: boolean, filterD: boolean, filterE: boolean, ignoreEntity: Entity, filterF: boolean): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `filterA` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.
- `checkVehicles` (boolean): Candidate category switch for the named class. Its individual effect requires confirmation.
- `checkPeds` (boolean): Candidate category switch for the named class. Its individual effect requires confirmation.
- `filterD` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed. Observed examples include false.
- `filterE` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed. Observed examples include false.
- `ignoreEntity` (Entity): Entity reference to exclude from the query or simulation, subject to confirmation for this variant.
- `filterF` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed. Observed examples include false.

## Returns

Tests occupancy around a point using object-class filters and an entity exclusion.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
