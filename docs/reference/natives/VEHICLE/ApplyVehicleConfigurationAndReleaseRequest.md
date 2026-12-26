---
name: ApplyVehicleConfigurationAndReleaseRequest
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# ApplyVehicleConfigurationAndReleaseRequest

Tries to apply a configuration and releases the request even on failure. True only confirms a resolved vehicle.

```lua
ApplyVehicleConfigurationAndReleaseRequest(vehicle: Vehicle, snapshotId: integer, requestId: integer, flags: uint32): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `snapshotId` (integer): ID of a saved configuration.
- `requestId` (integer): Temporary request ID allocated for this configuration.
- `flags` (uint32): Flags passed as supplied. Combinations are not confirmed yet.

## Returns

True if the vehicle was found, regardless of whether the configuration was applied.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ApplyVehicleConfigurationAndReleaseRequest(GetVehiclePedIsUsing(PlayerPedId()), 0, 0, 0))
```
