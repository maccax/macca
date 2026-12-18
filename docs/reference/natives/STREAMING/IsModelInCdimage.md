---
name: IsModelInCdimage
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsModelInCdimage

Checks whether the model is registered in the game's streaming data.

```lua
IsModelInCdimage(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.

## Returns

True if the model is registered in the game's streaming data, otherwise false.

## Notes

Client only.

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
