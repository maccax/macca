---
name: TryApplyVehicleConfigurationAndReleaseRequest
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# TryApplyVehicleConfigurationAndReleaseRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests the snapshot and releases the request if the vehicle exists. True means the vehicle was found.

```lua
TryApplyVehicleConfigurationAndReleaseRequest(vehicle: Vehicle, snapshotId: uint32, requestId: uint32, flags: uint32): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `snapshotId` (uint32): Captured configuration ID.
- `requestId` (uint32): Request to release after applying.
- `flags` (uint32): Application flags, 1 observed.

## Returns

Requests the snapshot and releases the request if the vehicle exists. True means the vehicle was found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- snapshotId: captured configuration ID
-- requestId: request to release after applying
-- flags: application flags, 1 observed
print(TryApplyVehicleConfigurationAndReleaseRequest(GetVehiclePedIsUsing(PlayerPedId()), snapshotId, requestId, flags))
```
