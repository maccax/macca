---
name: GetVehicleLinkedEntity
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleLinkedEntity

Tries to obtain a related entity from the vehicle and writes its reference to the output on success.

```lua
GetVehicleLinkedEntity(vehicle: Vehicle): (boolean, Entity)
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.

## Returns

- `result` (boolean): result
- `linkedEntity` (Entity): linkedEntity

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, linkedEntity = GetVehicleLinkedEntity(GetVehiclePedIsUsing(PlayerPedId()))
print(result, linkedEntity)
```
