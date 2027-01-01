---
name: SetEntityCoordsNoOffset
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityCoordsNoOffset

Moves an entity: its pivot goes exactly to the position given.

```lua
SetEntityCoordsNoOffset(entity: Entity, position: vector3, keepTasks: boolean = false, optionB: boolean = false, optionC: boolean = false, optionD: number = 0.0): void
```

## Parameters

- `entity` (Entity): Use an existing vehicle, ped or object.
- `position` (vector3): Each horizontal coordinate must be strictly between -32768 and 32768. At or below -200, the game can recalculate height from X and Y. A move of more than 20 units can use a different path for a ped.
- `keepTasks` (boolean): true: a ped keeps its gesture, its walk and its order through the move. false, the default, ends them: moved at each frame, it never starts a gesture; pushed once while walking, it stops.
- `optionB` (boolean): true resets several internal states. What it looks like is still to be confirmed.
- `optionC` (boolean): true probably makes the orientation of a character match its heading again after the move.
- `optionD` (number): Leave 0.0: it only counts for a vehicle, with no known effect.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Exact to the millimetre on a person, a car and seven objects (25/12/2026). A direct placement uses false, false, false, 0.0 after the position. The other options are not confirmed yet. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. Seen in game on 24/12/2026, six ways of moving a ped during a gesture: with keepTasks, every frame of it played, 57 of 57; without, none. Twenty pebbles, barks and pieces of litter (rock_granite_rough_scr_sml_01, rock_group_coast_02a, veg_debris_litter_sml_02...) stay drawn where they were created, while GetEntityCoords gives the new place: delete them and create them again (31/12/2026).

## Example

```lua
local function movePed(ped, position)
    SetEntityCoordsNoOffset(ped, position, false, false, false, 0.0)
end
```

See also: GetEntityHeading, GetEntityCoords, IsPlayerTeleportActive
