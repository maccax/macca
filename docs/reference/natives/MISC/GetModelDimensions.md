---
name: GetModelDimensions
kind: native
category: MISC
status: stable
confidence: verified
---

# GetModelDimensions

Gets the opposite corners of the model's local bounding box. An unknown model leaves both outputs unchanged.

```lua
GetModelDimensions(modelHash: Model): (vector3, vector3)
```

## Parameters

- `modelHash` (Model): 64-bit model ID.

## Returns

- `minimum` (vector3): Lower corner in model space.
- `maximum` (vector3): Upper corner in model space.

## Notes

Client only. Checked in game on 19/12/2026: the two corners of a car 2 m wide, 4.2 m long and 1.6 m high; a ped has no box and gives two zeros.

## Example

```lua
local minimum, maximum = GetModelDimensions('akane')
print(minimum, maximum)
```

See also: SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle, IsModelValid
