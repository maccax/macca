---
name: GetVehicleLinkedEntity
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleLinkedEntity

Returns an entity linked to the vehicle.

```lua
GetVehicleLinkedEntity(vehicle: Vehicle): (boolean, Entity)
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.

## Returns

- `found` (boolean): True when the game found it.
- `linkedEntity` (Entity): The entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, linkedEntity = GetVehicleLinkedEntity(GetVehiclePedIsUsing(PlayerPedId()))
print(found, linkedEntity)
```
