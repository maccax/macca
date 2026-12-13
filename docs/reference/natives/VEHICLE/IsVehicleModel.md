---
name: IsVehicleModel
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsVehicleModel

Checks whether the vehicle uses the specified model.

```lua
IsVehicleModel(vehicle: Vehicle, modelId: int64): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `modelId` (int64): 64-bit model identity. For an existing vehicle use GetEntityModel(vehicle). Preserve the returned value.

## Returns

true if the vehicle uses the specified model, otherwise false.

## Notes

Client only.
