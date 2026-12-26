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
SetEntityCoordsAndHeadingNoOffset(entity: Entity, position: vector3, heading: number, keepTasks: boolean = false, moveOptionB: boolean = true, placementValue: number = -1): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.
- `heading` (number): Heading around the vertical axis, in degrees.
- `keepTasks` (boolean): true: a ped keeps its gesture, its walk and its order through the move. false, the default, ends them: moved at each frame, it never starts a gesture; pushed once while walking, it stops.
- `moveOptionB` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1.
- `placementValue` (number): Additional placement scalar. -1 is used in calls. Its unit and other useful values are not confirmed yet. Seen in the game: -1.

## Returns

No return value.

## Notes

Client only. The game refuses a heading beyond four full turns (1440 degrees, either way). Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. Seen in game on 24/12/2026, six ways of moving a ped during a gesture: with keepTasks, every frame of it played, 57 of 57; without, none.

## Example

```lua
SetEntityCoordsAndHeadingNoOffset(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, true)
```

See also: PlaceEntityOnGroundProperly, SetEntityDynamic
