---
name: IsPedModelId
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsPedModelId

Tests whether the model represents a ped.

```lua
IsPedModelId(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

True if the model represents a ped, otherwise false.

## Notes

Client only.

See also: GetModelDimensions, ReleaseModelById, RequestModelById, IsVehicleModelId
