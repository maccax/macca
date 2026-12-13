---
name: IsThisModelABoat
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsThisModelABoat

Checks whether the model is classified as a boat.

```lua
IsThisModelABoat(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): 64-bit model identity. For an existing vehicle use GetEntityModel(vehicle). Preserve the returned value.

## Returns

true if the model is classified as a boat, otherwise false.

## Notes

Client only. The model is resolved before the category is checked.
