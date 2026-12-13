---
name: GetVehicleModelNumberOfSeats
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetVehicleModelNumberOfSeats

Returns the number of seats defined by a vehicle model.

```lua
GetVehicleModelNumberOfSeats(modelId: int64): integer
```

## Parameters

- `modelId` (int64): 64-bit model identity. For an existing vehicle use GetEntityModel(vehicle). Preserve the returned value.

## Returns

The number of seats defined by a vehicle model.

## Notes

Client only. An unresolved model or a model outside the vehicle class gives 0.
