---
name: SetEntityCoords
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityCoords

Moves an entity to a world position, with the bottom of its model at that height (SET_ENTITY_COORDS of the game, four options and a number).

```lua
SetEntityCoords(entity: Entity, position: vector3, keepTasks: boolean = false, moveOptionB: boolean = false, moveOptionC: boolean = false, moveOptionD: boolean = false, placementValue: number = 0.0): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres. z is where the bottom of the model goes, not its pivot: see the notes.
- `keepTasks` (boolean): true: a ped keeps its gesture, its walk and its order through the move. false, the default, ends them: moved at each frame, it never starts a gesture; pushed once while walking, it stops.
- `moveOptionB` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1, 0.
- `moveOptionC` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1.
- `moveOptionD` (boolean): Placement switch forwarded with the move. Its independent effect has not been isolated. Seen in the game: 1, 0.
- `placementValue` (number): Additional placement scalar. -1 is used in calls. Its unit and other useful values are not confirmed yet. Seen in the game: -1.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. The bottom of the model goes to z, measured in game on 25/12/2026: GetEntityCoords then reads 0.94 m more for a person, 0.78 m more for a car (akane), 0.32 m more for a building with foundations, and the same height for most objects of the game, whose pivot is at their base. To put the pivot exactly there, use SetEntityCoordsNoOffset. An object moved by a server script always goes by its pivot. Tried on 18/12/2026 with false, false, false, true, 0.0: the character is placed at the position asked. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. Seen in game on 24/12/2026, six ways of moving a ped during a gesture: with keepTasks, every frame of it played, 57 of 57; without, none.

## Example

```lua
SetEntityCoords(PlayerPedId(), vector3(-2031.6, -5680.0, 3.0), false, false, false, true, 0.0)
```

See also: SetEntityCoordsNoOffset, SetEntityHeading, GetEntityCoords
