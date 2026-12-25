---
name: SetEntityLodDist
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityLodDist

Sets how far the entity is drawn, in metres.

```lua
SetEntityLodDist(entity: Entity, lodDistance: integer): void
```

## Parameters

- `entity` (Entity): The object, vehicle or character to set.
- `lodDistance` (integer): How far it is drawn, in metres. 0 to 65535.

## Returns

No return value.

## Notes

Client only. Measured on two large objects of the game created by a client script: left alone, they are seen from 60 m and no longer from 100; set to 100, seen from 100 and not from 150; set to 300, seen from 300 and not from 450; set to 1000, still seen from 1,000. It holds on a frozen entity, and after you have gone away and come back; a new entity needs it again. One that is too far to be drawn still exists: DoesEntityExist stays true.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetEntityLodDist(vehicle, 600) end
```

See also: GetEntityLodDist
