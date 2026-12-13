---
name: SetEntityCoordsWithFourFlags
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityCoordsWithFourFlags

Moves the entity to a world position using four placement switches.

```lua
SetEntityCoordsWithFourFlags(entity: Entity, position: vector3, moveOptionA: boolean, moveOptionB: boolean, moveOptionC: boolean, moveOptionD: boolean, placementValue: number): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.
- `moveOptionA` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Observed values (0).
- `moveOptionB` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Observed values (1, 0).
- `moveOptionC` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Observed values (1).
- `moveOptionD` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Observed values (1, 0).
- `placementValue` (number): Additional placement scalar. -1 is used in calls. Its unit and other useful values are unconfirmed. Observed values (-1).

## Returns

No return value.

## Notes

Experimental client call.
