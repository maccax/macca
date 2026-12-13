---
name: IsVehicleModelId
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsVehicleModelId

Checks whether a model identifier describes a vehicle.

```lua
IsVehicleModelId(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

True if a model identifier describes a vehicle, otherwise false.

## Notes

Client only.

See also: GetModelDimensions, ReleaseModelById, RequestModelById, IsModelIdValid
