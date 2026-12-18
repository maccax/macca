---
name: RequestModel
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# RequestModel

Requests a model for asynchronous streaming. Poll its loading state before using it.

```lua
RequestModel(modelId: int64): void
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

No direct return value.

## Notes

Client only.

See also: GetModelDimensions, SetModelAsNoLongerNeeded, IsModelAVehicle, IsModelValid
