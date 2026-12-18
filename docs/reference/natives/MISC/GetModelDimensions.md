---
name: GetModelDimensions
kind: native
category: MISC
status: experimental
confidence: guess
---

# GetModelDimensions

Writes the two corners of the model's local bounding box when the model can be resolved.

```lua
GetModelDimensions(modelId: int64, lower: out vector3, upper: out vector3): void
```

## Parameters

- `modelId` (int64): Full 64-bit streaming model identifier, obtainable from GetEntityModel on an existing entity.
- `lower` (out vector3): Writable corner with minimum x, y and z in model-local coordinates.
- `upper` (out vector3): Writable corner with maximum x, y and z in model-local coordinates.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle, IsModelValid
