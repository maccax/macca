---
name: DoesVehicleHaveStuckVehicleCheck
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# DoesVehicleHaveStuckVehicleCheck

Checks whether the vehicle is registered for a stuck or rollover check.

```lua
DoesVehicleHaveStuckVehicleCheck(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Checks whether the vehicle is registered for a stuck or rollover check.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesVehicleHaveStuckVehicleCheck(GetVehiclePedIsUsing(PlayerPedId())))
```
