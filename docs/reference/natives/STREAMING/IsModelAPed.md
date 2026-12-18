---
name: IsModelAPed
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsModelAPed

Tests whether the model represents a ped.

```lua
IsModelAPed(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

True if the model represents a ped, otherwise false.

## Notes

Client only.

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
