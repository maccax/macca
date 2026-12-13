---
name: HasModelIdLoaded
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# HasModelIdLoaded

Checks whether the specified streaming model is loaded.

```lua
HasModelIdLoaded(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

True if the specified streaming model is loaded, otherwise false.

## Notes

Client only.

See also: GetModelDimensions, ReleaseModelById, RequestModelById, IsVehicleModelId
