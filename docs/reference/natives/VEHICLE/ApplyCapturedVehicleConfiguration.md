---
name: ApplyCapturedVehicleConfiguration
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# ApplyCapturedVehicleConfiguration

Applies a saved configuration to the vehicle. True means the request was accepted.

```lua
ApplyCapturedVehicleConfiguration(vehicle: Vehicle, snapshotId: integer, flags: uint32): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `snapshotId` (integer): ID of a saved configuration.
- `flags` (uint32): Flags passed as supplied. Combinations are not confirmed yet.

## Returns

Applies a saved configuration to the vehicle. True means the request was accepted.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ApplyCapturedVehicleConfiguration(GetVehiclePedIsUsing(PlayerPedId()), 0, 0))
```
