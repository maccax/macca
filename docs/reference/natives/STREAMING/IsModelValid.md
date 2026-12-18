---
name: IsModelValid
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# IsModelValid

Tests whether a model identifier resolves to a model definition.

```lua
IsModelValid(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

True if a model identifier resolves to a model definition, otherwise false.

## Notes

Client only.

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
