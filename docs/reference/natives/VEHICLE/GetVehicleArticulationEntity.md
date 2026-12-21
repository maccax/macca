---
name: GetVehicleArticulationEntity
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleArticulationEntity

Returns the entity linked to the first matching joint or a null reference.

```lua
GetVehicleArticulationEntity(vehicle: Vehicle): Entity
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Returns the entity linked to the first matching joint or a null reference.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleArticulationEntity(GetVehiclePedIsUsing(PlayerPedId())))
```
