---
name: SetEntityCoordsAndHeading
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityCoordsAndHeading

Sets the entity's world position and heading together.

```lua
SetEntityCoordsAndHeading(entity: Entity, position: vector3, heading: number, moveOptionA: boolean = false, moveOptionB: boolean = true, placementValue: number = -1): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.
- `heading` (number): Heading around the vertical axis, in radians.
- `moveOptionA` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Observed values (0).
- `moveOptionB` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Observed values (1).
- `placementValue` (number): Additional placement scalar. -1 is used in calls. Its unit and other useful values are unconfirmed. Observed values (-1).

## Returns

No return value.

## Notes

Client only. Heading is checked against an absolute limit of eight times pi. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityCoordsAndHeading(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0)
```

See also: SetEntityShouldFreezeWaitingOnCollision
