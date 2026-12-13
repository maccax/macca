---
name: IsThisModelATrain
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsThisModelATrain

Checks whether the model is classified as a train.

```lua
IsThisModelATrain(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): 64-bit model identity. For an existing vehicle use GetEntityModel(vehicle). Preserve the returned value.

## Returns

true if the model is classified as a train, otherwise false.

## Notes

Client only. A non-vehicle model gives false.
