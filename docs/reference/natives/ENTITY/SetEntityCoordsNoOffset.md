---
name: SetEntityCoordsNoOffset
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityCoordsNoOffset

Moves an entity to the supplied world position.

```lua
SetEntityCoordsNoOffset(entity: Entity, position: vector3, optionA: boolean = false, optionB: boolean = false, optionC: boolean = false, optionD: number = 0.0): void
```

## Parameters

- `entity` (Entity): Use an existing vehicle, ped or object.
- `position` (vector3): Each horizontal coordinate must be strictly between -32768 and 32768. At or below -200, the game can recalculate height from X and Y. A move of more than 20 units can use a different path for a ped.
- `optionA` (boolean): true probably keeps the current task of a character during the move.
- `optionB` (boolean): true resets several internal states. What it looks like is still to be confirmed.
- `optionC` (boolean): true probably makes the orientation of a character match its heading again after the move.
- `optionD` (number): Leave 0.0: it only counts for a vehicle, with no known effect.

## Returns

No return value.

## Notes

Client and server. A direct placement uses false, false, false, 0.0 after the position. The individual options are unconfirmed. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local function movePed(ped, position)
    SetEntityCoordsNoOffset(ped, position, false, false, false, 0.0)
end
```

See also: GetEntityHeading, GetEntityCoords, IsPlayerTeleportActive
