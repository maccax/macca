---
name: ApplyVehicleConfigurationAndReleaseRequest
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# ApplyVehicleConfigurationAndReleaseRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Tries to apply a configuration and releases the request even on failure. True only confirms a resolved vehicle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ApplyVehicleConfigurationAndReleaseRequest(vehicle, snapshotId, requestId, flags)
```
