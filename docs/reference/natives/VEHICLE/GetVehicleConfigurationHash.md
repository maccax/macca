---
name: GetVehicleConfigurationHash
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleConfigurationHash

Computes a vehicle configuration key, or zero on failure.

```lua
GetVehicleConfigurationHash(vehicle: Vehicle): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

The vehicle configuration key, or 0 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleConfigurationHash(GetVehiclePedIsUsing(PlayerPedId())))
```
