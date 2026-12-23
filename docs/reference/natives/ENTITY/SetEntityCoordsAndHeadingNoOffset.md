---
name: SetEntityCoordsAndHeadingNoOffset
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityCoordsAndHeadingNoOffset

Sets world position and heading without the usual placement offset.

```lua
SetEntityCoordsAndHeadingNoOffset(entity: Entity, position: vector3, heading: number, moveOptionA: boolean = false, moveOptionB: boolean = true, placementValue: number = -1): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.
- `heading` (number): Heading around the vertical axis, in degrees.
- `moveOptionA` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Observed values (0, 1).
- `moveOptionB` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Observed values (1).
- `placementValue` (number): Additional placement scalar. -1 is used in calls. Its unit and other useful values are unconfirmed. Observed values (-1).

## Returns

No return value.

## Notes

Client only. The game refuses a heading beyond four full turns (1440 degrees, either way). Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
SetEntityCoordsAndHeadingNoOffset(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, true)
```

See also: PlaceEntityOnGroundProperly, SetEntityDynamic
