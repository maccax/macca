---
name: SetEntityRotation
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityRotation

Sets the entity's Euler rotation using the requested rotation order.

```lua
SetEntityRotation(entity: Entity, rotation: vector3, rotationOrder: integer = 2, checkDead: boolean = true): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `rotation` (vector3): Euler angles in degrees. The z component is heading at rotation order 2.
- `rotationOrder` (integer): Euler order index, 0-5. Use the same order for reading and writing. Order 2 is observed. The axis sequence per index is not confirmed yet. Default is 2.
- `checkDead` (boolean): Life-state check flag. true is the observed setting. Its exact effect is not confirmed yet. Default is true.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Checked in game on 19/12/2026: it sets the entity's velocity back to zero. On a moving vehicle, call SetEntityVelocity after it, never before. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
local function levelEntity(entity)
    local angles = GetEntityRotation(entity, 2)
    SetEntityRotation(entity, vector3(0, 0, angles.z), 2, true)
end
```

See also: SetEntityVelocity, GetEntityRotation, SetEntityHeading, GetEntityCoords, SetVehicleOnGroundProperly
