---
name: RequestModelById
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# RequestModelById

Requests a model for asynchronous streaming. Poll its loading state before using it.

```lua
RequestModelById(modelId: int64): void
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

No direct return value.

## Notes

Client only.

See also: GetModelDimensions, ReleaseModelById, IsVehicleModelId, IsModelIdValid
