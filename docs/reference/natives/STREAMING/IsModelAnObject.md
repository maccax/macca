---
name: IsModelAnObject
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsModelAnObject

Checks whether the model represents a world object.

```lua
IsModelAnObject(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

True if the model represents a world object, otherwise false.

## Notes

Client only.

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
