---
name: CaptureVehicleConfiguration
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# CaptureVehicleConfiguration

Saves a vehicle configuration and returns its ID, or zero if rejected.

```lua
CaptureVehicleConfiguration(vehicle: Vehicle): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Saves a vehicle configuration and returns its ID, or zero if rejected.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CaptureVehicleConfiguration(GetVehiclePedIsUsing(PlayerPedId())))
```
