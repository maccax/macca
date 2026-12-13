---
name: ReleaseModelById
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# ReleaseModelById

Releases the calling script’s claim on a streaming model. Other users can keep it resident.

```lua
ReleaseModelById(modelId: int64): void
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

No direct return value.

## Notes

Client only.

See also: GetModelDimensions, RequestModelById, IsVehicleModelId, IsModelIdValid
