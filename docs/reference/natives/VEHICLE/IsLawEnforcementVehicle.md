---
name: IsLawEnforcementVehicle
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# IsLawEnforcementVehicle

Checks whether the vehicle is classified as a law-enforcement vehicle.

```lua
IsLawEnforcementVehicle(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.

## Returns

True for a vehicle classified as law enforcement.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsLawEnforcementVehicle(GetVehiclePedIsUsing(PlayerPedId())))
```
