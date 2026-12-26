---
name: GetVehicleTags
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetVehicleTags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Populates a caller-owned array with the vehicle's 32-bit tag hashes.

```lua
GetVehicleTags(vehicle: Vehicle, tags: int64): int64
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.
- `tags` (int64): Writable reference to a managed array of vehicle tag keys.

## Returns

- `tags` (int64): Not described yet.

## Notes

Experimental client call.
